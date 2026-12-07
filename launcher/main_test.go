package main

import (
    "os"
    "crypto/sha256"
    "fmt"
    "strings"
    "path/filepath"
    "testing"
)

func TestPreviousCompleteInstallation(t *testing.T) {
    root := t.TempDir()
    for _, dir := range []string{"9","10","12","install-incomplete"} {
        path := filepath.Join(root,dir)
        if err := os.Mkdir(path,0700); err != nil { t.Fatal(err) }
        if dir != "12" {
            if err := os.WriteFile(filepath.Join(path,"RSCode.exe"),[]byte("test"),0600); err != nil { t.Fatal(err) }
        }
    }
    if cachedBefore(root,0)!=10 || cachedBefore(root,10)!=9 || cachedBefore(root,9)!=0 {
        t.Fatal("unexpected cache selection")
    }
}

func TestManifestAndCache(t *testing.T) {
    root:=t.TempDir()
    exe:=[]byte("fixture executable")
    m:=[]byte(fmt.Sprintf(`{"schema_version":1,"version":"5.0.0-beta.1","source_commit":"%s","platform":"windows-x86_64","channel":"development-preview","files":{"RSCode.exe":{"size":%d,"sha256":"%x"}}}`,strings.Repeat("a",40),len(exe),sha256.Sum256(exe)))
    if e:=verifyExe(exe,m);e!=nil{t.Fatal(e)}
    if verifyExe([]byte("wrong"),m)==nil{t.Fatal("tampered binary accepted")}
    dir:=filepath.Join(root,"13")
    if e:=os.Mkdir(dir,0700);e!=nil{t.Fatal(e)}
    for n,d:=range map[string][]byte{"RSCode.exe":exe,"package-manifest.json":m}{
        if e:=os.WriteFile(filepath.Join(dir,n),d,0600);e!=nil{t.Fatal(e)}
    }
    if cachedBefore(root,0)!=13{t.Fatal("valid cache rejected")}
    if e:=os.WriteFile(filepath.Join(dir,"RSCode.exe"),[]byte("wrong"),0600);e!=nil{t.Fatal(e)}
    if cachedBefore(root,0)!=0{t.Fatal("tampered cache accepted")}
}
func TestDigestFormat(t *testing.T){
    if !validDigest("sha256:"+strings.Repeat("a",64)) || validDigest("sha256:test") || validDigest("sha256:"+strings.Repeat("z",64)){t.Fatal("digest validation")}
}
