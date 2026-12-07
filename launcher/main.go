// Tunix RS Code Windows launcher. Only successful push builds of the two
// maintained branches are eligible. The GitHub digest authenticates the mirror.
package main

import (
	"archive/zip"
	"bytes"
	"crypto/sha256"
	"encoding/json"
	"encoding/hex"
	"fmt"
	"io"
	"net/http"
	"os"
	"os/exec"
	"path/filepath"
	"strconv"
	"strings"
	"time"
)

const repo = "TunahanDso/pic_rust"
const api = "https://api.github.com/repos/" + repo

var client = http.Client{Timeout: 30 * time.Second}

func get(url string, limit int64) ([]byte, error) {
	r, e := client.Get(url)
	if e != nil {
		return nil, e
	}
	defer r.Body.Close()
	if r.StatusCode != 200 {
		return nil, fmt.Errorf("HTTP %d", r.StatusCode)
	}
	b, e := io.ReadAll(io.LimitReader(r.Body, limit+1))
	if int64(len(b)) > limit {
		return nil, fmt.Errorf("paket boyutu sınırı aşıldı")
	}
	return b, e
}
func query(path string, v any) error {
	b, e := get(api+path, 2<<20)
	if e != nil {
		return e
	}
	return json.Unmarshal(b, v)
}

type artifact struct {
	ID           int64
	Name, Digest string
	Expired      bool
}

func latest() (artifact, error) {
	var latest struct {
		Workflow_runs []struct {
			ID          int64
			Head_branch string
		}
	}
	e := query("/actions/workflows/rs-code-windows.yml/runs?event=push&status=success&per_page=30", &latest)
	if e != nil {
		return artifact{}, e
	}
	for _, run := range latest.Workflow_runs {
		if run.Head_branch != "main" && run.Head_branch != "feature/device-lab-encyclopedia" {
			continue
		}
		var list struct{ Artifacts []artifact }
		if e = query(fmt.Sprintf("/actions/runs/%d/artifacts", run.ID), &list); e != nil {
			return artifact{}, e
		}
		for _, a := range list.Artifacts {
			if !a.Expired && strings.HasPrefix(a.Name, "RSCode-") && strings.HasSuffix(a.Name, "-windows") && validDigest(a.Digest) {
				return a, nil
			}
		}
	}
	return artifact{}, fmt.Errorf("Windows paketi bulunamadı")
}
func validDigest(d string) bool {
    if !strings.HasPrefix(d,"sha256:") || len(d)!=71 { return false }
    _, e := hex.DecodeString(d[7:])
    return e==nil
}
func member(data []byte, match func(string) bool) ([]byte, error) {
	z, e := zip.NewReader(bytes.NewReader(data), int64(len(data)))
	if e != nil {
		return nil, e
	}
    var selected *zip.File
    for _, f := range z.File {
        if match(f.Name) {
            if selected != nil || !f.Mode().IsRegular() || f.UncompressedSize64 >= 100<<20 { return nil, fmt.Errorf("geçersiz veya yinelenen paket girdisi") }
            selected=f
        }
    }
    if selected==nil {return nil,fmt.Errorf("eksik paket")}
    r,e:=selected.Open()
    if e!=nil{return nil,e}
    defer r.Close()
    contents,e:=io.ReadAll(io.LimitReader(r,100<<20))
    if e!=nil{return nil,e}
    if uint64(len(contents))!=selected.UncompressedSize64{return nil,fmt.Errorf("paket girdi uzunluğu uyuşmuyor")}
    return contents,nil
}

var bootstrap []byte
var bootstrapID int64

func install(root string, a artifact) error {
	b, e := get(fmt.Sprintf("https://nightly.link/%s/actions/artifacts/%d.zip", repo, a.ID), 100<<20)
	if e != nil {
		return e
	}
	if fmt.Sprintf("sha256:%x", sha256.Sum256(b)) != a.Digest {
		return fmt.Errorf("paket özeti uyuşmuyor")
	}
	return unpack(root, a.ID, b)
}
type fileEvidence struct { Size int64; SHA256 string }
type packageManifest struct {
    SchemaVersion int `json:"schema_version"`
    Version string
    SourceCommit string `json:"source_commit"`
    Platform string
    Channel string
    Files map[string]fileEvidence
}
func verifyExe(exe, manifest []byte) error {
    var m packageManifest
    if len(manifest)>1<<20 {return fmt.Errorf("manifest too large")}
    if e:=json.Unmarshal(manifest,&m);e!=nil{return e}
    f,ok:=m.Files["RSCode.exe"]
    if m.SchemaVersion!=1 || m.Platform!="windows-x86_64" || m.Channel!="development-preview" || m.Version=="" || len(m.SourceCommit)!=40 ||
        !ok || len(exe)==0 || f.Size!=int64(len(exe)) || f.SHA256!=fmt.Sprintf("%x",sha256.Sum256(exe)){
        return fmt.Errorf("EXE/manifest uyuşmuyor")
    }
    return nil
}
func unpack(root string, id int64, b []byte) error {
	inner, e := member(b, func(n string) bool { return strings.HasSuffix(n, ".zip") })
	if e != nil {
		return e
	}
	exe, e := member(inner, func(n string) bool { return n == "RSCode.exe" })
	if e != nil {
		return e
	}
    manifest,e:=member(inner,func(n string)bool{return n=="package-manifest.json"})
    if e!=nil{return fmt.Errorf("paket manifesti gerekli: %w",e)}
    if e=verifyExe(exe,manifest);e!=nil{return e}
    dst := filepath.Join(root, strconv.FormatInt(id, 10))
	tmp, e := os.MkdirTemp(root, "install-")
	if e != nil {
		return e
	}
	defer os.RemoveAll(tmp)
	if e = os.WriteFile(filepath.Join(tmp, "RSCode.exe"), exe, 0755); e != nil {
		return e
	}
    if e=os.WriteFile(filepath.Join(tmp,"package-manifest.json"),manifest,0600);e!=nil{return e}
	return os.Rename(tmp, dst)
}
// Legacy installed versions are retained for compatibility; new packages have
// a manifest and are rechecked before selection. Local receipts are not signatures.
func usableCache(dir string) bool {
    exePath:=filepath.Join(dir,"RSCode.exe")
    s,e:=os.Lstat(exePath)
    if e!=nil || !s.Mode().IsRegular() || s.Size()<=0 || s.Size()>=100<<20{return false}
    mp:=filepath.Join(dir,"package-manifest.json")
    ms,e:=os.Lstat(mp)
    if os.IsNotExist(e){return true} // legacy installation
    if e!=nil || !ms.Mode().IsRegular() || ms.Size()>1<<20{return false}
    manifest,e:=os.ReadFile(mp);if e!=nil{return false}
    exe,e:=os.ReadFile(exePath);return e==nil&&verifyExe(exe,manifest)==nil
}
func cachedBefore(root string, ceiling int64) int64 {
	var best int64
	dirs, _ := os.ReadDir(root)
	for _, d := range dirs {
		n, e := strconv.ParseInt(d.Name(), 10, 64)
		if e == nil && n > best && (ceiling == 0 || n < ceiling) {
			if d.IsDir() && usableCache(filepath.Join(root,d.Name())) {
				best = n
			}
		}
	}
	return best
}
func run() error {
    local:=os.Getenv("LOCALAPPDATA")
    if local=="" || !filepath.IsAbs(local){return fmt.Errorf("LOCALAPPDATA geçersiz")}
	root := filepath.Join(local, "Tunix", "RSCode")
	if e := os.MkdirAll(root, 0755); e != nil {
		return e
	}
	fmt.Println("Tunix RS Code | Windows güncellemeleri denetleniyor…")
	id := cachedBefore(root, 0)
	if len(os.Args) > 1 && os.Args[1] == "--previous" {
		previous := cachedBefore(root, id)
		if previous == 0 {
			return fmt.Errorf("önceki bir paket henüz kurulu değil")
		}
		return exec.Command(filepath.Join(root, strconv.FormatInt(previous, 10), "RSCode.exe"), os.Args[2:]...).Start()
	}
	if id == 0 && len(bootstrap) > 0 {
		if err := unpack(root, bootstrapID, bootstrap); err != nil {
			return err
		}
		id = cachedBefore(root, 0)
	}
	a, e := latest()
	if e == nil && a.ID > id {
		fmt.Println("Doğrulanmış Windows paketi indiriliyor…")
		e = install(root, a)
	}
	id = cachedBefore(root, 0)
	if e != nil {
		fmt.Println(e)
	}
	if id == 0 {
		return fmt.Errorf("ilk kurulum için GitHub ve nightly.link bağlantısı gerekli")
	}
	cmd := exec.Command(filepath.Join(root, strconv.FormatInt(id, 10), "RSCode.exe"), os.Args[1:]...)
	return cmd.Start()
}
func main() {
	if e := run(); e != nil {
		fmt.Println(e, "\nKapatmak için Enter.")
		fmt.Scanln()
		os.Exit(1)
	}
}
