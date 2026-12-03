package main

import (
    "os"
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
