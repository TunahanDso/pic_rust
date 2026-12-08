# Quick fix quality — beta.2.3 candidate

Exact case correction only: RustPIC reports a register identifier and location; if the target supports its canonical spelling, correct that token. Repeat up to eight times. The final source must fully compile, otherwise no proposal. Other register names are never substituted, deleted or guessed. Immutable-binding candidate search is bounded to 32 lexical matches; no general semantic refactor. Existing missing-main behavior retained. Full build acceptance is not proof of correct hardware behavior.

A proposal records the active document ID, original source bytes and exact target. Source or target invalidation drops the proposal; tab switches are checked before preview and again before apply. Apply rechecks compilation, changes only editor memory, and does not save, export or flash. Preview displays the contiguous changed line range (may include unchanged lines between separate edits), target and before/after text. Scrollable full changed region; no diff algorithm or color-coded per-token markup claimed.

Manual acceptance: use two lowercase register names in F887, inspect proposal, switch to F877A or another tab, confirm no stale apply; edit source, repeat; verify compiler rejects unrelated missing register, nine corrections and unsupported target. Test long source, CRLF/Unicode and narrow window. No physical test or GUI click test performed by this commit.

TR: En fazla sekiz kesin register harf düzeltmesi tek öneride; tüm kaynak derlenmeden öneri yok. Etkin belge, kaynak veya hedef değişirse eski öneri iptal edilir. Önizleme önce/sonra satırlarını gösterir. Kaydetme veya karta yükleme otomatik değildir.
