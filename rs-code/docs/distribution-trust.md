# Distribution & Trust — beta.1 candidate
CI produces Windows ZIP and Linux tar.gz, preserving existing Windows artifact naming and adding a SHA-256 sidecar. Each inner package contains bilingual changelogs, documentation, a dependency inventory and package-manifest.json. Manifest records exact source commit, candidate version, platform, channel and per-file byte size and SHA-256. CI reopens archive and compares every entry. Archive ordering/timestamps/modes are deterministic for identical bytes and same compression implementation; actual executable builds are not yet reproducible. Cargo lockfile generated during CI is hashed, not committed. Python 3.12 stdlib only.

Windows launcher keeps the GitHub API outer artifact digest check and requires valid inner manifest for all new installs. It extracts only the executable and manifest, rejects duplicate matched entries and checks EXE hash/size. New manifested caches checked again during selection. Old installed versions without manifest still selectable for backward compatibility; old remote packages or embedded bootstrap without manifest now rejected by new launcher. IDE's existing direct previous-installation shortcut is not covered by this new launcher check. Local manifests are not tamper-proof receipts and deleting them can cause legacy fallback; hostile local filesystem not covered. No publisher signature/Authenticode or protected key. A checksum is not proof of publisher identity. No installer or formal release created. Linux package has no automatic updater. Do not redistribute external proprietary toolchains.

Manual verification: download artifact, extract outer archive, compare inner ZIP SHA-256 using Get-FileHash or Linux sha256sum -c against sidecar from trusted channel, then inspect package manifest. Candidate build only. Test clean Windows/Linux, missing/corrupted manifest, launch/rollback, offline fallback, failed download, existing installations and permissions. Confirm licenses/notice, actual reproducible builds, signing keys and independently tested installer before stable commercial distribution.

TR: Taşınabilir paketler dosya bazlı SHA-256, kaynak commit'i ve bağımlılık envanteri taşır; CI arşivi yeniden doğrular. Yeni launcher manifestli EXE'leri denetler. Eski kurulumlar uyumluluk için doğrulanmadan kullanılabilir; kod imzası değildir. İmzalı installer ve ticari yayın yoktur.

## Independent package audit

Beta.2.2 adds `scripts/verify_preview.py` (Python 3.12, standard library). With the inner ZIP/tar.gz, independently trusted digest and exact expected commit/version/platform:

```text
python scripts/verify_preview.py --archive <inner-archive> --sha256 <trusted-64-hex> --commit <exact-40-hex> --version 5.0.0-beta.2.2 --platform windows-x86_64
```

Use linux-x86_64 for tar.gz. Exit 0 reports integrity; exit 2 rejects malformed/mismatched packages. No archive member is executed or extracted. A temporary bounded copy (160 MiB compressed, existing parser 128 MiB payload) is deleted after audit. Common Windows alias/collision checks are conservative and not a full filesystem emulator. Untrusted adjacent checksum alone does not authenticate origin; obtain expected digest from a separate trusted channel. CI uses its own generated sidecar to check packaging consistency, not independent publisher identity. JSON report explicitly denies publisher verification and release authorization. Manual clean install/rollback and signing remain open.

TR: Paketi çalıştırmadan önce beklenen güvenilir SHA-256, kesin commit, sürüm ve platform ile doğrula. Sonuç yalnız bütünlüktür, imza veya ticari yayın izni değildir.
