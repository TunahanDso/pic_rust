# Release archive / Sürüm arşivi

Open Start → Release archive, Help → Release archive, Control Center or Ctrl+Shift+P and search Release archive. Search versions or words in the current language, filter historical previews/non-prereleases/candidates, expand a version, copy its notes or the entire archive. Existing Windows previous-installation control is retained at Start. No network is required to read the bundled archive.

Canonical sources: rs-code/CHANGELOG.md and rs-code/CHANGELOG.tr.md. Every code/documentation update must amend both files with the same version heading and substantive changes, fixes, security changes, testing status and limitations; use [candidate] for unaccepted work. Before version bump remove candidate marker only once the release criteria pass, update Cargo.toml, README and evidence together. Never claim an installed or released version merely because a candidate exists. Do not rewrite historical records or fill missing alpha versions with guesses. Historical source notes are not a complete commit log. Git history link is optional and requires browser/network.

TR: Arşiv mevcut derlemeyle birlikte gelir, kendiliğinden GitHub geçmişini çekmez. Her değişiklik iki CHANGELOG dosyasına kaydedilmelidir. Aday kayıt kabul edilene kadar aday kalır. Mevcut derleme etiketi Cargo sürümünden okunur. Eski notlar korunur; eksik tarih/sürüm uydurulmaz.
