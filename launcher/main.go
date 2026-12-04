// Tunix RS Code Windows launcher. Only successful push builds of the two
// maintained branches are eligible. The GitHub digest authenticates the mirror.
package main

import (
	"archive/zip"
	"bytes"
	"crypto/sha256"
	"encoding/json"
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
			if !a.Expired && strings.HasPrefix(a.Name, "RSCode-") && strings.HasSuffix(a.Name, "-windows") && strings.HasPrefix(a.Digest, "sha256:") {
				return a, nil
			}
		}
	}
	return artifact{}, fmt.Errorf("Windows paketi bulunamadı")
}
func member(data []byte, match func(string) bool) ([]byte, error) {
	z, e := zip.NewReader(bytes.NewReader(data), int64(len(data)))
	if e != nil {
		return nil, e
	}
	for _, f := range z.File {
		if match(f.Name) && f.UncompressedSize64 < 100<<20 {
			r, e := f.Open()
			if e != nil {
				return nil, e
			}
			defer r.Close()
			return io.ReadAll(io.LimitReader(r, 100<<20))
		}
	}
	return nil, fmt.Errorf("eksik paket")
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
func unpack(root string, id int64, b []byte) error {
	inner, e := member(b, func(n string) bool { return strings.HasSuffix(n, ".zip") })
	if e != nil {
		return e
	}
	exe, e := member(inner, func(n string) bool { return n == "RSCode.exe" })
	if e != nil {
		return e
	}
	dst := filepath.Join(root, strconv.FormatInt(id, 10))
	tmp, e := os.MkdirTemp(root, "install-")
	if e != nil {
		return e
	}
	defer os.RemoveAll(tmp)
	if e = os.WriteFile(filepath.Join(tmp, "RSCode.exe"), exe, 0755); e != nil {
		return e
	}
	return os.Rename(tmp, dst)
}
func cachedBefore(root string, ceiling int64) int64 {
	var best int64
	dirs, _ := os.ReadDir(root)
	for _, d := range dirs {
		n, e := strconv.ParseInt(d.Name(), 10, 64)
		if e == nil && n > best && (ceiling == 0 || n < ceiling) {
			if s, e := os.Stat(filepath.Join(root, d.Name(), "RSCode.exe")); e == nil && s.Mode().IsRegular() {
				best = n
			}
		}
	}
	return best
}
func run() error {
	root := filepath.Join(os.Getenv("LOCALAPPDATA"), "Tunix", "RSCode")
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
