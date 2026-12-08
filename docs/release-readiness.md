# RC.1 preparation — release readiness

This is the beta.2.1 development package, not RC acceptance. Beta.2 exact commit [47d08a54099451eb90a79d629c97248d1c0ae0ae](https://github.com/TunahanDso/pic_rust/commit/47d08a54099451eb90a79d629c97248d1c0ae0ae) passed RustPIC, AVR, Linux and Windows CI at inspection. No manual GUI, physical or commercial acceptance is inferred. The template ledger is intentionally all pending and tied to the inspected beta.2 SHA; make a separate ledger for any later exact candidate. Do not put private user evidence in the public repo.

| Gate | Required evidence |
|---|---|
| ci | Exact-commit CI and package verification / CI ve paket doğrulaması |
| install | Clean Windows/Linux installation and rollback / Temiz kurulum ve geri dönüş |
| gui | Manual editor, diagnostics, visual and accessibility review / Editör, teşhis, görsel ve erişilebilirlik incelemesi |
| safety | No known critical safety or data-loss defects after triage / Kritik güvenlik/veri kaybı hatası incelemesi |
| bench | Physical qualification for explicitly claimed targets only / Yalnız iddia edilen hedefler için fiziksel yeterlilik |
| pilot | Independent user acceptance and actual feedback / Bağımsız kullanıcı kabulü |
| rights | Distribution rights, license notices and dependency review / Dağıtım hakları ve lisans incelemesi |
| commerce | Commercial/tax/payment/refund/support readiness and real price evidence / Ticari/vergi/ödeme/iade/destek hazırlığı |
| trust | Publisher identity, signing and update/rollback acceptance / Yayıncı kimliği, imza ve güncelleme kabulü |

Copy `docs/release-readiness-template.json` to a private review location, set the exact candidate SHA, fill each gate only after independent review with role, evidence references and note. Use `python scripts/release_readiness.py --ledger <file> --commit <exact-sha>`. Add `--require-complete` to fail with exit 1 when anything is pending/blocked; invalid data returns 2. The tool checks structure and exact commit binding only, not evidence authenticity, scope, freshness, reviewer authority or actual commercial readiness. It never publishes, authorizes release, or modifies files. CI runs synthetic unit tests; it does not mark the manual gates passed. Review real evidence and scope before any RC or stable designation.

TR: Beta.2'nin dört CI süreci başarılı; RC için temiz kurulum, görsel inceleme, fiziksel kanıt, kullanıcı kabulü ve dağıtım/ticari haklar ayrıca gereklidir. Şablon boş bırakılmıştır; gerçek kanıt olmadan başarılı işaretleme yapılmaz. Yapı kontrolü gerçek kanıt doğrulaması değildir.
