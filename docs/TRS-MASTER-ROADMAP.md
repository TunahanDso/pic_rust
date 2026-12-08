# TUNIX RS CODE — TRS Master Product & Engineering Roadmap
**Belge:** TRS-RM-001 | **Revizyon:** 1.0 | **Tarih:** 2026-12-07  
**Başlangıç:** 5.0.0-alpha.27, commit d8bedc14988efc916cc37100e7c6a9b520c6d3d5  
**Durum:** Önerilen ürün/teknik plan; aşağıdaki gelecek özellikler uygulanmış değildir. Sürüm numaraları ve hedef metrikler plan niteliğindedir; test ve talep kapıları sağlanmadan sürüm yayınlanmaz.

## 0. Derleyici çekirdeği öncelik revizyonu (beta.2.4)

Dış incelemede bildirilen mimari eksikler güncel beta.2.3 kaynaklarıyla karşılaştırıldı. [RustPIC Core Engineering Program](compiler-core-roadmap.md) bu yol haritasına ek ve öncelik düzeltmesidir. Interrupt ABI, çağrı/ifade modeli, tipli IR, RAM yerleşimi, HAL ve bağımsız çevre birimi doğrulaması artık yalnız 7.x/8.x geleceğine ertelenmez. 5.x aday dalında küçük testli dil/çekirdek paketleriyle ilerle; 6.x/7.x platform genişlemesini kritik çekirdek hataları ve açık kabul kapıları pahasına öne alma. Fiziksel doğrulama ve ticari kabul hiçbir yazılım testiyle ikame edilmez. İlk beta.2.4 aday değişikliği çağrı scratch spill; tam ISR/IR/HAL henüz yok.

## 0.1 Mimari istikrar ve kapsam kilidi (beta.2.25)

İkinci dış değerlendirme metadata üzerinden büyük dosyalar ve kapsam risklerini bildirdi. Güncel kaynak ve kanonik kılavuzlar incelendi. [Architecture Stabilization Program](architecture-stabilization.md) çekirdek geliştirme programıyla birlikte önceliklidir. 5.x satışa hazır PIC16 çekirdeği, mevcut IDE/programlayıcı ve doğrulama kapılarına odaklanır. Yeni platformlar, geniş 3B/analog/dijital ikiz, eklenti pazarı ve dış entegrasyon genişlemeleri sonraki fazlara ertelenir; mevcut deneysel AVR/Proteus/araç yetenekleri silinmez veya fiziksel olarak doğrulanmış sayılmaz. Yeni küçük özellik ancak çekirdek, güvenlik, doğrulama ya da mevcut laboratuvar kabulüne doğrudan katkı sağlıyorsa alınır. Refaktör tek başına yeni release kapısı başarısı sayılmaz. İlk paket altı UI/lifecycle modülü; state ve programlayıcı ayrıştırması kademeli devam eder. CEP-07 tipli HIR/MIR, mevcut syn frontend ve native encoder korunarak ayrı testli geçiştir; baştan yazım değildir.

## 1. Misyon, sınırlar ve ticari tez

Tunix RS Code (TRS), gömülü yazılım, devre tasarımı, eğitim, ölçüm, fiziksel donanım ve sistem simülasyonu arasında ortak proje modeli kuran, çevrimdışı çalışabilen, Rust merkezli bütünleşik mühendislik laboratuvarıdır. Hedef bir başka genel amaçlı metin editörü değil; öğrenciden araştırmacıya kadar bir kullanıcının fikirden ölçülmüş fiziksel prototipe ulaşırken araçlar arasında bağlam kaybetmemesidir. RustPIC deneysel Rust alt kümesidir; Rust dilinin tamamı değildir. Gerçek Rust destekleri ayrı adaptörlerdir. C/C++, Python, assembly, HDL, IEC 61131-3 gibi seçenekler farklı çalışma zamanları ve lisanslar ile ileride ayrı ayrı desteklenebilir.

İlk müşteri: kendi laboratuvar deneylerini geliştiren öğrenci, öğretim görevlisi, tekniker veya eğitim kurumu. İlk ücretli değer: doğrulanmış PIC deneyleri, etkileşimli bağlantı rehberi, açıklanabilir hata teşhisi, kaydedilebilir deney ölçümleri. Ücretsiz IDE ve derleyici rakipleriyle salt derleme konusunda yarışma. Önce satışa hazır çekirdek, sonra geniş platform. Yeni mimari eklemek satış kapısının ön koşulu değildir.

### 1.1 Ürün ailesi
- **TRS Core:** editör, proje modeli, build, native RustPIC; ücretsiz temel sürüm adayı.
- **TRS Lab:** devre, montaj, dijital simülasyon, ölçüm, gerçek donanım deneyleri.
- **TRS Learn:** çevrimdışı dersler, interaktif uygulama, öğrenci/öğretmen deney paketleri.
- **TRS Connect:** programlayıcı, seri port, protokol, dış araç ve cihaz adaptörleri.
- **TRS Twin:** çok alanlı modelleme, SIL/MIL/HIL, zaman senkronizasyonu.
- **TRS Worlds:** Unity, Unreal, Godot, robotik ve sanal fizik ortamları.
- **TRS Studio:** ürün ailesini birleştiren profesyonel çalışma alanı; kurumsal özellikler isteğe bağlı.
- **TRS SDK:** belgeli eklenti ve otomasyon API'si. İsimler planlanan modül markaları; mevcut crate'lerin yeniden adlandırılması şart değil.

## 2. Mevcut sistem envanteri (alpha.27)

| Alan | Repo kanıtı | Gerçek durum / açık sınır |
|---|---|---|
| Derleyici | src/compiler.rs, src/pic16.rs, src/device.rs | Native PIC16 HEX; kısıtlı Rust sözdizimi, u8 ve belirli dil yapıları; tam rustc değil |
| PIC hedefleri | docs/device-profiles.md | F882/883/884/886/887 ve F873A/874A/876A/877A; profillerin varlığı fiziksel doğrulama değildir |
| IDE | rs-code/src/main.rs | Rust eframe/egui, proje/tabs, ayarlar, komutlar, konsol, kısmi dil desteği |
| AVR | rs-code/src/avr.rs | Uno R3/Nano Classic için deneysel gerçek Rust no_std/Cargo; harici toolchain ve yükleyici |
| PIC simülasyonu | src/simulator.rs, rs-code/src/signal_studio.rs | Kısıtlı instruction-cycle model; tüm çevre birimleri veya elektriksel simülasyon değil |
| Montaj | rs-code/src/assembly_scene.rs | Projeksiyon tabanlı interaktif referans bileşenler, kamera ve netler; fiziksel PCB/ölçülü 3B motor değil |
| Devre | rs-code/src/custom_circuit.rs, virtual_circuit.rs | 14 referans bileşen türü, basit dijital topology; analog solver yok, desteklenmeyen net bilinmiyor |
| Ölçüm | virtual_instruments.rs, external_trace.rs | Dijital scope/istatistik ve CSV; fiziksel voltaj veya akım ölçümü değildir |
| Proteus | proteus_bridge.rs, proteus_automation.rs | Netlist, HEX, iz aktarımı ve deneysel Windows UIA; gerçek ortak simülasyon veya native binary edit yok |
| Programlayıcı | programmer.rs, programmer_dashboard.rs | IPECMD adaptörü, mock testler, legacy PICkit3 teşhisleri; bench doğrulaması eksik |
| Öğrenme | docs/encyclopedia, learn.rs | 22 mevcut çift dilli ders, iki kılavuz; içerik ve fiziksel deneyler ayrıca denetlenmeli |
| Dağıtım | launcher/main.go, updates.rs, .github/workflows | Windows/Linux ve AVR/PIC CI başarıları; imzalı installer/release yok |
| Pazar | GitHub meta | İnceleme anında 0 star, 0 fork, 0 release; müşteri talebi verisi yok |
| Lisans | GitHub meta | Tanımlı repo lisansı yok; kamuya açık kaynak kod ticari lisans değildir |

Son dört CI akışı başarılı: RustPIC, Windows, Linux, Arduino AVR. Bkz. [Windows run](https://github.com/TunahanDso/pic_rust/actions/runs/47655153629), [Linux run](https://github.com/TunahanDso/pic_rust/actions/runs/47655153625). Bu sonuçlar gerçek GUI ve fiziksel programlama yeterliliğini kanıtlamaz. README sürüm etiketi alpha.22 olarak geride kalmıştı; sürüm için Cargo.toml ve CHANGELOG esas alınır.

## 3. Hedef mimari

Aşağıdaki şema hedef durumdur. Mevcut tek uygulamayı bir defada yeniden yazma; sınırları testlerle kademeli çıkar.

~~~mermaid
flowchart TD
    UI["TRS Shell / egui / command bus"] --> APP["Workspace + Use Cases"]
    CLI["Headless CLI / CI"] --> APP
    APP --> PM["Project Graph + Artifact Store"]
    APP --> BUILD["Build Orchestrator"]
    APP --> LAB["Lab + Learning + Instruments"]
    APP --> SIM["Simulation Session Manager"]
    APP --> DEV["Device Gateway"]
    BUILD --> AD["Toolchain Adapters"]
    AD --> PIC["RustPIC"]
    AD --> AVR["Cargo AVR"]
    AD --> FUT["ARM / ESP / RP / RISC-V (planned)"]
    LAB --> NET["Circuit IR + Pin / Net Model"]
    SIM --> NET
    SIM --> TIME["Clock + Event Scheduler"]
    TIME --> CPU["MCU Models"]
    TIME --> ELEC["Electrical Models"]
    TIME --> PHY["Plant / Physics Models"]
    DEV --> HW["PICkit / Serial / SWD / JTAG"]
    TIME --> BR["TRS Bridge / Twin Protocol"]
    BR --> UNITY["Unity"]
    BR --> UE["Unreal"]
    BR --> EXT["Godot / ROS 2 / FMI / Python"]
    APP --> SDK["Permissioned Plugin Host"]
    APP --> REPORT["Trace / Evidence / Reports"]
~~~

### 3.1 Önerilen bileşen ve veri sözleşmeleri

| Modül (öneri) | Sorumluluk | Sahip olmaması gereken sorumluluk |
|---|---|---|
| trs-project | Manifest, dependency DAG, migration, paths, assets | GUI ve donanım erişimi |
| trs-model | Board, Pin, Net, Component, port, units, provenance | Sürücü çalıştırma |
| trs-build | Build plan, toolchain, diagnostics, artifacts | Canlı fiziksel yazma |
| trs-sim | Sanal zaman, event queue, state, snapshots | Gerçek cihaz yetkilendirmesi |
| trs-instruments | Trace, triggers, sampling, metrics, export | Desteklenmeyen analog ölçü iddiası |
| trs-device | Discover, identity, capability, program/verify, disconnect | Gizli güç verme veya otomatik erase |
| trs-bridge | Versioned IPC, schemas, session, transport | Keyfi shell çalıştırma |
| trs-plugins | Capability grants, SDK, version checking, isolation | Varsayılan ağ/dosya/cihaz izni |
| trs-learn | Lesson, lab, rubric, evidence, localization | Öğrenci adına teslim/sınav işlemi |
| trs-ui | Layout, accessibility, editor, tools, notifications | İş kurallarının tek kaynağı olmak |
| trs-cli | Headless build/test/doctor/replay | Varsayılan gerçek donanım yazma |

Başlangıç noktası mevcut src/ ve rs-code/src/ yapısı; bu isimler hedef sınırlar, zorunlu yeni crate listesi değildir. Rust model ve simülasyon çekirdeği; Go launcher gerektiğinde korunabilir. Unity C#, Unreal C++, Python SDK ve TS/JS web viewer uygun sınır adaptörleridir.

### 3.2 Tek proje gerçeği

~~~mermaid
flowchart LR
    A[".trs manifest"] --> G["Canonical Project Graph"]
    S["Firmware sources"] --> G
    C["Circuit/netlist"] --> G
    M["Mechanical model / URDF / glTF"] --> G
    E["Experiment / scenarios"] --> G
    G --> B["Build snapshot + hash"]
    G --> V["Assembly / schematic views"]
    B --> T["Simulation + trace"]
    B --> H["Verified flash / hardware"]
    T --> R["Evidence report"]
    H --> R
~~~

Önerilen manifest v2: schema_version, project_id, name, targets[], sources[], boards[], circuits[], models[], experiments[], toolchain_lock, dependencies, permissions, units, transport, build_profiles. V1 .trs dosyaları geriye uyumlu açılmalı; migration önce kopya ve dry run, sonra atomik kayıt. Mutlak/kaçan path ve symlink denetimi. Workspace değişimi artifact hash ve onayları geçersiz kılar. Derleme, devre, simülasyon ve gerçek yükleme aynı immutable build snapshot'ına referans verir. Artifact içeriği SHA-256, hedef kimliği, toolchain sürümü, manifest hash ve doğrulama sonucu ile kayıt altına alınır.

### 3.3 Zaman ve doğruluk modeli

Sanal saat monoton integer ticks, SI birimleri ve açık dönüştürme; duvar saati yalnızca UI ve canlı telemetri. MCU cycle, discrete event, elektriksel solver ve fizik engine frame farklı ölçeklerde çalışabilir. Sabit/adaptif adım arayüzü, zero-order hold, latency budget, bounded queue ve deterministik seed. Render hızı simülasyon zamanını yönetmez. Desteklenmeyen periferik veya devre unknown/unsupported olarak raporlanır; ölçüm kaynakları SIM_DIGITAL, SIM_ANALOG, EXTERNAL_TRACE, REAL_DEVICE diye ayrılır. No fabricated waveform. HIL gerçek zaman garantisi yoksa soft real-time olarak etiketlenir.

~~~mermaid
sequenceDiagram
    participant S as TRS Scheduler
    participant M as Virtual MCU
    participant P as Plant/Engine
    participant I as Instrument
    S->>M: advance(t0,t1,inputs)
    M-->>S: output events + cycle count
    S->>P: step(t0,t1,actuator outputs)
    P-->>S: sensor samples + units + quality
    S->>I: timestamped events
    S->>M: apply next sampled inputs
~~~

### 3.4 Donanım güvenliği

~~~mermaid
stateDiagram-v2
    [*] --> Disconnected
    Disconnected --> Identified: read-only discover
    Identified --> Prepared: target + fresh build + wiring review
    Prepared --> Approved: explicit operator confirmation
    Approved --> Programming: capability / voltage checks
    Programming --> Verifying: explicit successful write
    Verifying --> Completed: independent verify and identity
    Programming --> Fault: timeout or error
    Verifying --> Fault: mismatch
    Prepared --> Fault: unsafe or unknown condition
    Fault --> Disconnected: manual recovery
    Completed --> Disconnected: detach
~~~

No automatic erase, retry, power or reset release. No remote/untrusted plugin writes. Physical testing isolated low-current target, measured voltage, correct ICSP, operator present. Existing checks must not be weakened for convenience. Device capabilities deny by default; unknown target means blocked by default. Emergency stop/fail-safe for plant/actuator HIL belongs to verified external hardware and operator, not a marketing promise.

## 4. Sürüm sistemi ve iş paketleri

5.x mevcut dalı stabilize eder; 6.x eğitim laboratuvarını ürünleştirir; 7.x çok hedefli profesyonel IDE; 8.x simulation/digital twin; 9.x Worlds; 10.x ekip/otomasyon; 11.x Frontier. Numaralar rezervdir, tarih taahhüdü değildir. Her paket: neden + görevler + ölçülebilir kabul + bağımlılık. **P0** ilk ürünün zorunlusu, **P1** doğrulanmış çekirdek sonrası, **P2** müşteri talebiyle, **R** araştırma. Aynı anda en fazla bir aktif sürüm ve bir küçük araştırma spike. P0 bitmeden P2/R geliştirme başlatılmaz.

### 5 — FOUNDATION / ilk ücretli pilot öncesi

#### TRS 5.0.0-alpha.28 — Baseline & Product Doctor [P0]
- **Bağımlılık:** alpha.27.
- **İşler:** Sürüm kaynağını Cargo.toml ile eşleştir; main/feature farkını yaz; support matrix oluştur (OS/target/feature evidence); salt-okunur doctor için toolchain/paths/serial/programmer raporu; support bundle redaction; eksik lisans envanteri.
- **Kabul:** README sürümü doğru; doctor gerçek cihaz yazmaz; sentetik eksik/bozuk toolchain vakaları testli; rapor kullanıcı dizini/secrets içermiyor.
- **Durum:** planlandı; issue/PR ve kanıt bağlantısı tamamlandığında buraya eklenir.

#### TRS 5.0.0-alpha.29 — Firmware Evidence [P0]
- **Bağımlılık:** alpha.28.
- **İşler:** Compiler regression corpus; golden HEX + disassembly; simulator/independent Python differential; unsupported syntax diagnostics; bank/page boundary, stack depth, arithmetic overflow, configuration; reproducible build metadata.
- **Kabul:** Dokuz profil ayrı rapor; 20 golden senaryo; no stale artifact; test failure publication engeller.
- **Durum:** planlandı; issue/PR ve kanıt bağlantısı tamamlandığında buraya eklenir.

#### TRS 5.0.0-alpha.30 — PIC Bench I — F887 [P0]
- **Bağımlılık:** alpha.29.
- **İşler:** Gerçek F887 ve mevcut PICkit3/IPE sürümleri için program/verify; blink, button, keypad, LCD, timer PWM; fiziksel bağlantı fotoğrafı ve trace; mock vs bench ayrımı; güvenlik checklist.
- **Kabul:** En az 3 tekrar her temel deney, HEX hash ve ölçüm logu; herhangi bir hatada success yok; ölçümler gerçek kullanıcı tarafından onaylı.
- **Durum:** planlandı; issue/PR ve kanıt bağlantısı tamamlandığında buraya eklenir.

#### TRS 5.0.0-alpha.31 — PIC Bench II — Profiles [P0]
- **Bağımlılık:** alpha.30.
- **İşler:** F877A test; cihaz pinout/SFR/config fixture; unsupported profiles explicit experimental; adapter capabilities; fault recovery.
- **Kabul:** F887 ve F877A sonuçları ayrı; yanlış model simülasyonu block; diğer 7 profil doğrulama yoksa experimental.
- **Durum:** planlandı; issue/PR ve kanıt bağlantısı tamamlandığında buraya eklenir.

#### TRS 5.0.0-alpha.32 — Guided Lab Pack [P0]
- **Bağımlılık:** alpha.30.
- **İşler:** 6 özgün deney: blink, button, keypad, LCD, PWM, UART; adım adım bağlantı, pin table, kontrol listesi, örnek kod, beklenen trace ve ölçüm; İngilizce/Türkçe; öğrenci kendi kodunu yazabilir.
- **Kabul:** 6 deney clean machine ile açılıp build olur; 2 dış testçi yönergeyle ilk deney tamamlar; kaynak hakları denetlenir.
- **Durum:** planlandı; issue/PR ve kanıt bağlantısı tamamlandığında buraya eklenir.

#### TRS 5.0.0-alpha.33 — Safety & Recovery [P0]
- **Bağımlılık:** alpha.31.
- **İşler:** Atomic save, crash recovery, file migration tests, cancellation, stale build invalidation, permission prompts, malformed manifest/import limits, no automatic flash.
- **Kabul:** 50 fixture negatif test; restore test; timeout ve disconnect fail safe; Windows/Linux CI.
- **Durum:** planlandı; issue/PR ve kanıt bağlantısı tamamlandığında buraya eklenir.

#### TRS 5.0.0-alpha.34 — First Run & Accessibility [P0]
- **Bağımlılık:** alpha.32.
- **İşler:** Splash/start hub polish; guided first project; searchable command palette; keyboard focus, zoom, high contrast, localization; error actions; offline onboarding.
- **Kabul:** 5 yeni kullanıcıdan 4'ü bağımsız 15 dk içinde sanal blink; klavye ile temel görevler; TR/EN string audit.
- **Durum:** planlandı; issue/PR ve kanıt bağlantısı tamamlandığında buraya eklenir.

#### TRS 5.0.0-beta.1 — Distribution & Trust [P0]
- **Bağımlılık:** alpha.33,34.
- **İşler:** Reproducible portable packages; installer proposal, checksums, signed artifacts when keys available; update channel and rollback; dependency SBOM, notices, IP/license inventory, release notes.
- **Kabul:** Temiz Windows ve Linux test; SHA verification; rollback; public releases only with artifacts; lisans/marka kararı sahibi onaylar.
- **Durum:** planlandı; issue/PR ve kanıt bağlantısı tamamlandığında buraya eklenir.

#### TRS 5.0.0-beta.2 — Customer Discovery Build [P0]
- **Bağımlılık:** beta.1.
- **İşler:** Feedback form; anonymous opt-in metrics or manual logs; landing page/demo; onboarding and lab support FAQ; 50 testers and 10 educator outreach goal; pricing interview; no payment before truthful scope.
- **Kabul:** Minimum 10 independent lab completions; 5 explicit price signals; actual paid pilot only if delivery/refund/legal setup ready; otherwise diagnose demand.
- **Durum:** planlandı; issue/PR ve kanıt bağlantısı tamamlandığında buraya eklenir.

#### TRS 5.0.0-rc.1 — Commercial Acceptance [P0]
- **Bağımlılık:** beta.2.
- **İşler:** Bug triage, device matrix, crash/error log review; separate supported and experimental features; pricing/license draft; refund terms, privacy, offline mode, support SLA limited.
- **Kabul:** 0 known critical data-loss/safety bugs; clean install, build, sim, flash only qualified target; release checklist and verified docs.
- **Durum:** beta.2.1 hazırlık altyapısı: [yayın kanıt defteri ve denetimi](release-readiness.md). RC kabulü henüz bekliyor.

#### TRS 5.0.0 — Foundation Stable [P0]
- **Bağımlılık:** rc.1.
- **İşler:** Tag release; distributable package, immutable release notes, migration/rollback, guide, public support status; launch only after release gate; no unsupported commercial claims.
- **Kabul:** All P0 gate evidence linked; real external user acceptance; no fabricated demand/benchmark; if failed remain RC.
- **Durum:** planlandı; issue/PR ve kanıt bağlantısı tamamlandığında buraya eklenir.

### 6 — LAB / eğitim laboratuvarı

#### TRS 6.0 — Circuit Graph [P1]
- **Bağımlılık:** 5 stable.
- **İşler:** Canonical pin/net/component IR, IDs, units, provenance; import old project; ERC for shorts/unpowered/open signals; pin alternate-function conflict; undo/redo.
- **Kabul:** Round-trip fixtures and ERC expected outcomes; unsupported components unknown.
- **Durum:** planlandı; issue/PR ve kanıt bağlantısı tamamlandığında buraya eklenir.

#### TRS 6.1 — Assembly Studio [P1]
- **Bağımlılık:** 6.0.
- **İşler:** Actual 3D camera candidate, glTF assets, DIP/breadboard/component pin anchors, snap-to-grid, assembly step playback, accessible 2D fallback, connection overlay.
- **Kabul:** Pin anchor matches validated device table; 6 verified lab boards; 2D and 3D agree on graph.
- **Durum:** planlandı; issue/PR ve kanıt bağlantısı tamamlandığında buraya eklenir.

#### TRS 6.2 — Component Library [P1]
- **Bağımlılık:** 6.0.
- **İşler:** Versioned symbols, footprints and 3D assets; datasheet provenance; BOM variants, tolerance/ratings, local pack registry; import review and licensing.
- **Kabul:** 50 curated parts, unit and pin validation, no unknown manufacturer specs invented.
- **Durum:** planlandı; issue/PR ve kanıt bağlantısı tamamlandığında buraya eklenir.

#### TRS 6.3 — Digital Circuit Lab [P1]
- **Bağımlılık:** 6.0.
- **İşler:** Event-driven logic, tri-state/unknown, contention, switches, debouncing, LEDs, 7-segment, HD44780 and keypad models; model capability matrix.
- **Kabul:** Golden timing and I/O fixtures; comparison against bench; no analog claims.
- **Durum:** planlandı; issue/PR ve kanıt bağlantısı tamamlandığında buraya eklenir.

#### TRS 6.4 — Instrument Studio [P1]
- **Bağımlılık:** 6.3.
- **İşler:** Multi-channel logic analyzer; triggers, bookmarks, serial decode UART/I2C/SPI, VCD/CSV export, cursors, min/max decimation, provenance.
- **Kabul:** Trace roundtrip; known period/duty test; bounded memory; unsupported decode visible.
- **Durum:** planlandı; issue/PR ve kanıt bağlantısı tamamlandığında buraya eklenir.

#### TRS 6.5 — Experiment Workbench [P1]
- **Bağımlılık:** 6.1–6.4.
- **İşler:** Experiment DSL: goals, wiring, preconditions, expected observable values and tolerances; editable steps, report template, offline quiz, custom lab creation.
- **Kabul:** 10 authorable labs; reports clearly separate measured, simulated and manual data.
- **Durum:** planlandı; issue/PR ve kanıt bağlantısı tamamlandığında buraya eklenir.

#### TRS 6.6 — Classroom Pilot [P1]
- **Bağımlılık:** 6.5.
- **İşler:** Teacher local assignment packages, rubric, instructor-owned keys, import/export, offline roster IDs, feedback; no automatic third-party submission.
- **Kabul:** One opt-in institution pilot target; data minimization, student consent, instructor review; no private course material without license.
- **Durum:** planlandı; issue/PR ve kanıt bağlantısı tamamlandığında buraya eklenir.

#### TRS 6.7 — Board & Netlist Exchange [P2]
- **Bağımlılık:** 6.0.
- **İşler:** KiCad-supported import/export subset, SDF/PADS existing adapter polish, footprint refs, pin mapping diff; Proteus manual bridge and separately verified UIA.
- **Kabul:** Roundtrip on documented subset; preserve unknown fields; no proprietary binary rewriting.
- **Durum:** planlandı; issue/PR ve kanıt bağlantısı tamamlandığında buraya eklenir.

#### TRS 6.8 — Lab Stable & Paid Packs [P1]
- **Bağımlılık:** 6.5,6.6.
- **İşler:** Student paid lab packs, institution offline entitlement, free core intact; support matrix, accessibility and localized guides.
- **Kabul:** Real payment and refund flow only after tax/license readiness; pilot feedback and support cost tracked.
- **Durum:** planlandı; issue/PR ve kanıt bağlantısı tamamlandığında buraya eklenir.

### 7 — PROFESSIONAL IDE / çok hedefli ve çok dilli

#### TRS 7.0 — Workspace Graph [P1]
- **Bağımlılık:** 5 stable.
- **İşler:** Manifest v2, multi-project workspace, target graph, build artifacts, dependency lock, migration/backup; CLI parity.
- **Kabul:** Legacy .trs migration and rollback tested; same CLI/UI artifact hash.
- **Durum:** planlandı; issue/PR ve kanıt bağlantısı tamamlandığında buraya eklenir.

#### TRS 7.1 — Editor Next [P2]
- **Bağımlılık:** 7.0.
- **İşler:** Text model, incremental parser, LSP client, diagnostics navigation, symbol search, refactor preview, diff/merge; Rust analyzer for real Rust only; PIC dialect dedicated language server.
- **Kabul:** No fake Rust compatibility; large file responsiveness benchmark; edit/undo tests.
- **Durum:** planlandı; issue/PR ve kanıt bağlantısı tamamlandığında buraya eklenir.

#### TRS 7.2 — Build Orchestrator [P1]
- **Bağımlılık:** 7.0.
- **İşler:** Toolchain provider interface: discover, install instructions, resolve, build, clean, artifact, cancel; sandbox boundary; explicit trust for Cargo scripts; CMake/Make adapters later.
- **Kabul:** Build cancellation, malicious path test, deterministic fixtures; no arbitrary code without consent.
- **Durum:** planlandı; issue/PR ve kanıt bağlantısı tamamlandığında buraya eklenir.

#### TRS 7.3 — PIC Toolchains [P2]
- **Bağımlılık:** 7.2.
- **İşler:** Native RustPIC improvements with formal grammar/IR; optional XC8/assembly integration via installed external tools; debug map and source line table; no bundling without rights.
- **Kabul:** Golden code generation + device docs + known optimizer limits; independent backend tests.
- **Durum:** planlandı; issue/PR ve kanıt bağlantısı tamamlandığında buraya eklenir.

#### TRS 7.4 — Arduino & AVR [P1]
- **Bağımlılık:** 7.2.
- **İşler:** Qualify Uno R3/Nano Classic physical upload; avr-hal/no_std; optional arduino-cli C++ adapter, serial monitor and board identity.
- **Kabul:** 2 boards with blink/PWM/UART bench evidence; failure cannot reuse stale HEX.
- **Durum:** planlandı; issue/PR ve kanıt bağlantısı tamamlandığında buraya eklenir.

#### TRS 7.5 — ARM Studio [P2]
- **Bağımlılık:** 7.2.
- **İşler:** STM32 first one explicit board, probe-rs/OpenOCD/GDB adapters, CMSIS-SVD, cargo embed, C/C++ toolchain; add family only with evidence.
- **Kabul:** One board build/flash/debug verified; license review; capability matrix.
- **Durum:** planlandı; issue/PR ve kanıt bağlantısı tamamlandığında buraya eklenir.

#### TRS 7.6 — ESP & Connectivity [P2]
- **Bağımlılık:** 7.2.
- **İşler:** ESP32 selected board Rust esp-hal or ESP-IDF adapter; Wi-Fi/BLE example, secure credential handling, serial logs.
- **Kabul:** One supported board with reproducible build and local connectivity; no stored secret in logs.
- **Durum:** planlandı; issue/PR ve kanıt bağlantısı tamamlandığında buraya eklenir.

#### TRS 7.7 — RP & RISC-V [P2]
- **Bağımlılık:** 7.2.
- **İşler:** RP2040/RP2350 and one RISC-V board candidates; USB boot, PIO examples, target-specific debug; staged separate acceptance.
- **Kabul:** Per-board flash + serial evidence, unsupported architectures explicit.
- **Durum:** planlandı; issue/PR ve kanıt bağlantısı tamamlandığında buraya eklenir.

#### TRS 7.8 — Debugger Studio [P2]
- **Bağımlılık:** 7.3–7.7.
- **İşler:** DAP/GDB adapters, breakpoints, watches, registers, memory, peripheral views, call stack, trace; conditional breakpoints only when supported.
- **Kabul:** Adapter capability and target tests; simulator and hardware state visually distinct.
- **Durum:** planlandı; issue/PR ve kanıt bağlantısı tamamlandığında buraya eklenir.

#### TRS 7.9 — Device Passport & Packages [P2]
- **Bağımlılık:** 7.0,7.2.
- **İşler:** Board pack format, pinout, voltage, clock, ABI, support level, fixture, provenance, signed registry metadata; version conflict resolution.
- **Kabul:** 10 validated pack fixtures; bad signature/unsafe voltage blocked; offline install.
- **Durum:** planlandı; issue/PR ve kanıt bağlantısı tamamlandığında buraya eklenir.

### 8 — TWIN / simülasyon ve dijital ikiz

#### TRS 8.0 — Deterministic Simulation Kernel [P1]
- **Bağımlılık:** 6.3,7.0.
- **İşler:** Integer time, event queues, seeds, snapshot/replay, clock adapters, scenario runner, headless mode.
- **Kabul:** Same seed/build yields identical event hash; overflow/cancel tests.
- **Durum:** planlandı; issue/PR ve kanıt bağlantısı tamamlandığında buraya eklenir.

#### TRS 8.1 — Peripheral Models [P2]
- **Bağımlılık:** 8.0.
- **İşler:** GPIO/interrupts/timers/PWM/UART/I2C/SPI/ADC model interfaces; model fidelity matrix; unknown propagation; coverage per MCU.
- **Kabul:** Compare documented register behavior and bench traces; no full-chip claims.
- **Durum:** planlandı; issue/PR ve kanıt bağlantısı tamamlandığında buraya eklenir.

#### TRS 8.2 — Electrical Solver Gateway [P2]
- **Bağımlılık:** 6.0,8.0.
- **İşler:** SPICE adapter research, DC/transient solver for supported elements, analog-digital thresholds, convergence limits, units and licensing; use validated solver rather than invent SPICE.
- **Kabul:** RC/RL/diode reference cases with tolerances; nonconvergence visibly stops; electrical results labeled simulation.
- **Durum:** planlandı; issue/PR ve kanıt bağlantısı tamamlandığında buraya eklenir.

#### TRS 8.3 — Plant Studio [P2]
- **Bağımlılık:** 8.0.
- **İşler:** State-space/ODE models, DC motor, actuator, encoder, mass-spring and thermal plant; parameter units, saturation/noise, discrete control; Rust reference models.
- **Kabul:** Compare analytic solutions; stable time step; documented validity range.
- **Durum:** planlandı; issue/PR ve kanıt bağlantısı tamamlandığında buraya eklenir.

#### TRS 8.4 — Control & Identification [P2]
- **Bağımlılık:** 8.3,6.4.
- **İşler:** PID tuning in simulation, response metrics, Bode/step, parameter fit from measured data, estimator experiments; no safety-critical auto tuning.
- **Kabul:** Reference benchmark; data train/validation split; uncertainty and units visible.
- **Durum:** planlandı; issue/PR ve kanıt bağlantısı tamamlandığında buraya eklenir.

#### TRS 8.5 — SIL / MIL Scenario Lab [P2]
- **Bağımlılık:** 8.0,8.3.
- **İşler:** Virtual firmware plus plant; assertion DSL, test matrix, disturbances, bounded fault injection, reproducible report, Monte Carlo seeds.
- **Kabul:** Regression suite 20 scenarios; deterministic report; faults never target real hardware by default.
- **Durum:** planlandı; issue/PR ve kanıt bağlantısı tamamlandığında buraya eklenir.

#### TRS 8.6 — TwinLink v1 [P1]
- **Bağımlılık:** 8.0.
- **İşler:** Versioned local IPC session handshake, port schema, state/commands, sequence/timestamps, backpressure, limits, reconnect, record/replay, read-only default.
- **Kabul:** Golden wire fixtures Rust/C#/Python; reject stale/oversized/out-of-order messages; unauthorized commands denied.
- **Durum:** planlandı; issue/PR ve kanıt bağlantısı tamamlandığında buraya eklenir.

#### TRS 8.7 — HIL Gateway [P2]
- **Bağımlılık:** 8.5,8.6,5 stable.
- **İşler:** Real/virtual source routing, explicit session arm, external watchdog/emergency stop, rate limits, device isolation, latency/jitter report; real-time claims only validated.
- **Kabul:** Test on isolated low-energy bench; disconnect goes safe per independent circuit; no automatic actuation.
- **Durum:** planlandı; issue/PR ve kanıt bağlantısı tamamlandığında buraya eklenir.

#### TRS 8.8 — FMI & Model Exchange [R]
- **Bağımlılık:** 8.0,8.6.
- **İşler:** FMI 3.0.x co-simulation adapter prototype; FMU sandbox/native trust, doStep, variable metadata, unit mapping; master algorithm separately specified; optional Modelica integration.
- **Kabul:** Reference FMU roundtrip and error handling; no conformance claim without validation.
- **Durum:** planlandı; issue/PR ve kanıt bağlantısı tamamlandığında buraya eklenir.

### 9 — WORLDS / Unity, Unreal, Godot ve robotik

#### TRS 9.0 — World Bridge SDK [P1]
- **Bağımlılık:** 8.6.
- **İşler:** Language-neutral .proto/JSON schema, binary trace, local IPC/TCP, typed ports, SDK samples; simulation authority and clock negotiation; schema compatibility.
- **Kabul:** Rust + C# + C++ + Python golden handshake and replay; localhost default; disconnect test.
- **Durum:** planlandı; issue/PR ve kanıt bağlantısı tamamlandığında buraya eklenir.

#### TRS 9.1 — Unity Connector [P2]
- **Bağımlılık:** 9.0,8.3.
- **İşler:** Unity Package (C#), editor mapping inspector, runtime bridge, Rigidbody actuator mapping, raycast/encoder virtual sensors, configurable units, recording; optional C ABI native plugin only if needed.
- **Kabul:** Sample scene motor/encoder/button; fixed update sync, reconnect, latency report; no firmware flash from Unity.
- **Durum:** planlandı; issue/PR ve kanıt bağlantısı tamamlandığında buraya eklenir.

#### TRS 9.2 — Unreal Connector [P2]
- **Bağımlılık:** 9.0.
- **İşler:** Unreal C++ runtime plugin and editor module, Blueprint nodes, component bindings, Chaos rigid-body actuator/sensor samples, coordinate/units conversion, packaging.
- **Kabul:** One packaged demo, fixed-step co-sim test, Blueprint signal map, transport failure safely stops virtual scene.
- **Durum:** planlandı; issue/PR ve kanıt bağlantısı tamamlandığında buraya eklenir.

#### TRS 9.3 — Godot Connector [P2]
- **Bağımlılık:** 9.0.
- **İşler:** GDExtension or GDScript network client, inspector nodes, motor/encoder demo, headless scene; avoid shared ABI unless needed.
- **Kabul:** Demo replay equivalence and graceful disconnect; license compatibility.
- **Durum:** planlandı; issue/PR ve kanıt bağlantısı tamamlandığında buraya eklenir.

#### TRS 9.4 — World Asset Pipeline [P2]
- **Bağımlılık:** 6.1,9.0.
- **İşler:** glTF/URDF/SDF import subset, scale, transforms, semantic ports, collision proxies, articulation, asset provenance; no third-party asset redistribution without rights.
- **Kabul:** Known dimensions and coordinate-frame tests, consistent origin/handedness and units.
- **Durum:** planlandı; issue/PR ve kanıt bağlantısı tamamlandığında buraya eklenir.

#### TRS 9.5 — Robotics Lab [P2]
- **Bağımlılık:** 9.0,8.5.
- **İşler:** ROS 2 adapter, topic/TF mapping, Gazebo bridge exploration, robot model, encoder/IMU/range sensors, control scenarios; optional Hydronom integration after IP clearance.
- **Kabul:** Simulated differential drive or marine demo; timestamps, frame mapping and watchdog; no unsafe autonomous field deployment.
- **Durum:** planlandı; issue/PR ve kanıt bağlantısı tamamlandığında buraya eklenir.

#### TRS 9.6 — Virtual Factory [R]
- **Bağımlılık:** 9.2,8.5.
- **İşler:** Conveyor, pick-and-place, PLC signal tags, OPC UA/MQTT read-only adapters first, digital twin dashboard, virtual commissioning; optional Dyegen integration after consent.
- **Kabul:** Small virtual cell scenario, fault/recovery replay; real industrial write requires separate safety design.
- **Durum:** planlandı; issue/PR ve kanıt bağlantısı tamamlandığında buraya eklenir.

#### TRS 9.7 — XR Engineering Lab [R]
- **Bağımlılık:** 9.4,6.5.
- **İşler:** OpenXR optional guided assembly, hand interaction, lab experiment overlay, accessibility fallback, camera alignment uncertainty; no AR measurement guarantees.
- **Kabul:** One training scene, user testing, privacy review, fallback desktop.
- **Durum:** planlandı; issue/PR ve kanıt bağlantısı tamamlandığında buraya eklenir.

#### TRS 9.8 — World Engine Connector [R]
- **Bağımlılık:** 9.4.
- **İşler:** Import authorized terrain/scene semantic objects from Tunix World Engine, sensor scenarios and robot twins; geo reference, LOD and streaming; no unauthorized map cache or extraction.
- **Kabul:** One licensed/synthetic scene, world-coordinate mapping, deterministic replay; license sign-off.
- **Durum:** planlandı; issue/PR ve kanıt bağlantısı tamamlandığında buraya eklenir.

#### TRS 9.9 — Worlds SDK Preview [P2]
- **Bağımlılık:** 9.1–9.3.
- **İşler:** Document integration compatibility, packaged example projects, CI smoke tests where engine licenses permit, plugin release policy.
- **Kabul:** At least one externally reproduced Unity and Unreal demo; engine version matrix and explicit unsupported features.
- **Durum:** planlandı; issue/PR ve kanıt bağlantısı tamamlandığında buraya eklenir.

### 10 — STUDIO / SDK, ekip ve ölçeklenebilir ürün

#### TRS 10.0 — Plugin Host [P2]
- **Bağımlılık:** 7.0,9.0.
- **İşler:** Manifest capabilities, versioned API, WASM/process isolation candidates, budgets, signed distribution, revocation, safe mode, no arbitrary device access.
- **Kabul:** Malicious plugin fixtures, permissions and timeout; unsigned extensions opt-in.
- **Durum:** planlandı; issue/PR ve kanıt bağlantısı tamamlandığında buraya eklenir.

#### TRS 10.1 — Visual Systems Studio [P2]
- **Bağımlılık:** 6.0,8.0.
- **İşler:** Typed block diagrams and statecharts, event-flow validation, optional code generation with traceability, explicit units and latency.
- **Kabul:** Golden model to code and roundtrip; no unsupported semantics silently dropped.
- **Durum:** planlandı; issue/PR ve kanıt bağlantısı tamamlandığında buraya eklenir.

#### TRS 10.2 — Assistant & Local Intelligence [P2]
- **Bağımlılık:** 7.1,10.0.
- **İşler:** Opt-in local LLM, retrieval from approved datasheets, citations, diff suggestions, compiler errors explained, no autonomous shell/flash; optional cloud with consent.
- **Kabul:** Prompt injection test, no secret export; generated changes review and build; uncertain pinouts labeled.
- **Durum:** planlandı; issue/PR ve kanıt bağlantısı tamamlandığında buraya eklenir.

#### TRS 10.3 — Git & Team Workspace [P2]
- **Bağımlılık:** 7.0.
- **İşler:** Git status/diff/history, merge conflict UI, branch templates, project share packages; optional remote accounts, read-only defaults.
- **Kabul:** Conflict/merge fixtures; explicit commits/push; no secret/token logging.
- **Durum:** planlandı; issue/PR ve kanıt bağlantısı tamamlandığında buraya eklenir.

#### TRS 10.4 — Automation & CI Studio [P2]
- **Bağımlılık:** 7.2,8.5.
- **İşler:** Headless build/test/replay matrix, report artifacts, GitHub Actions examples, signed provenance, hardware runner explicit opt-in.
- **Kabul:** Same artifacts on clean runner; no remote flashing by default; failure blocks release.
- **Durum:** planlandı; issue/PR ve kanıt bağlantısı tamamlandığında buraya eklenir.

#### TRS 10.5 — Lab Fleet & Classroom [P2]
- **Bağımlılık:** 6.8,10.3.
- **İşler:** Offline-first seat/license management, instructor organization, device reservations, local telemetry export, access controls, retention and deletion.
- **Kabul:** Tenant separation tests, offline operation, institution data processing terms and accessibility review.
- **Durum:** planlandı; issue/PR ve kanıt bağlantısı tamamlandığında buraya eklenir.

#### TRS 10.6 — Marketplace & Registry [P2]
- **Bağımlılık:** 10.0,7.9.
- **İşler:** Curated packs for components, labs, models, adapters; package provenance and license checks; refunds and support policy; avoid unreviewed executable downloads.
- **Kabul:** Registry rollback, tamper checks, review and clear license notices.
- **Durum:** planlandı; issue/PR ve kanıt bağlantısı tamamlandığında buraya eklenir.

#### TRS 10.7 — Commercial Operations [P2]
- **Bağımlılık:** 5 stable, demand proven.
- **İşler:** Entitlement service optional, offline signed license, billing provider selection, currency/tax invoices, activation privacy, free trial, customer support; no invasive DRM.
- **Kabul:** Real customer-approved purchase/refund, offline grace, safe license expiry; never blocks saving user data.
- **Durum:** planlandı; issue/PR ve kanıt bağlantısı tamamlandığında buraya eklenir.

### 11 — FRONTIER / ileri araştırma (ürün taahhüdü değil)

#### TRS 11.0 — FPGA & HDL Lab [R]
- **Bağımlılık:** 7.2,8.0.
- **İşler:** Verilog/VHDL adapters, supported simulator integration, waveform/logic visualization, FPGA board packs, pin constraint check; tool licenses.
- **Kabul:** One counter/UART HDL demo; simulation vs bitstream clear; hardware only with proper constraints.
- **Durum:** planlandı; issue/PR ve kanıt bağlantısı tamamlandığında buraya eklenir.

#### TRS 11.1 — Industrial Automation Studio [R]
- **Bağımlılık:** 9.6,10.1.
- **İşler:** IEC 61131-3 ST/LD/FBD exploration, OpenPLC-compatible isolated simulator, IO maps, Modbus and OPC UA; not certified PLC.
- **Kabul:** Virtual process demo; interoperability tested; no live plant writes without independent approvals.
- **Durum:** planlandı; issue/PR ve kanıt bağlantısı tamamlandığında buraya eklenir.

#### TRS 11.2 — Mixed-Signal & Power Twin [R]
- **Bağımlılık:** 8.2,8.3.
- **İşler:** Power converter and motor-drive models, thermal/electrical coupling, energy budget; simulation only, validation with low-energy lab.
- **Kabul:** Known converter reference models and error range; dangerous voltage experiments excluded.
- **Durum:** planlandı; issue/PR ve kanıt bağlantısı tamamlandığında buraya eklenir.

#### TRS 11.3 — Edge AI Lab [R]
- **Bağımlılık:** 7.5–7.7,8.5.
- **İşler:** TinyML inference benchmark, quantization, model deployment metadata, resource budgets, simulated sensors; optional external model tooling.
- **Kabul:** Reproducible latency/RAM metrics on named target; model license and dataset provenance.
- **Durum:** planlandı; issue/PR ve kanıt bağlantısı tamamlandığında buraya eklenir.

#### TRS 11.4 — Distributed Simulation Fabric [R]
- **Bağımlılık:** 8.6,9.0.
- **İşler:** Multi-process orchestration, sharded worlds, clock synchronization, checkpointing, remote lab isolation; network loss simulation.
- **Kabul:** Two nodes with replay and bounded latency; no hard real-time claim.
- **Durum:** planlandı; issue/PR ve kanıt bağlantısı tamamlandığında buraya eklenir.

#### TRS 11.5 — Design Space Explorer [R]
- **Bağımlılık:** 8.5,10.1.
- **İşler:** Parameter sweeps, optimization/Pareto views, power/performance/cost objectives, BOM alternatives, uncertainty.
- **Kabul:** Repeatable seeded reference search; recommendations not fabricated verification.
- **Durum:** planlandı; issue/PR ve kanıt bağlantısı tamamlandığında buraya eklenir.

#### TRS 11.6 — Digital Thread & Requirements [R]
- **Bağımlılık:** 10.4.
- **İşler:** Requirements-to-test-to-asset traceability, evidence graph, versioned engineering report, optional SysML exchange; no compliance certification claim.
- **Kabul:** Every selected requirement links to test/artifact; orphan/missing evidence reported.
- **Durum:** planlandı; issue/PR ve kanıt bağlantısı tamamlandığında buraya eklenir.

#### TRS 11.7 — Remote Teaching Lab [R]
- **Bağımlılık:** 8.7,10.5.
- **İşler:** Reservation and supervised low-voltage remote bench, camera/data minimization, physical isolation/kill switch, access audit; separate threat model.
- **Kabul:** Independent hardware safety and school approval required; otherwise simulation-only.
- **Durum:** planlandı; issue/PR ve kanıt bağlantısı tamamlandığında buraya eklenir.

#### TRS 11.8 — Engineering Copilot Agents [R]
- **Bağımlılık:** 10.2,10.4.
- **İşler:** Bounded propose-build-sim-test loop, sandbox budget, review diffs, references, reproducibility; no unrestricted device/finance/network actions.
- **Kabul:** Agent cannot flash or execute arbitrary commands; approval and audit test; generated code never auto marketed as verified.
- **Durum:** planlandı; issue/PR ve kanıt bağlantısı tamamlandığında buraya eklenir.

#### TRS 11.9 — Unified Engineering Workbench [R]
- **Bağımlılık:** prior proven modules.
- **İşler:** Federated firmware, circuit, plant, robot and factory twin; extensible workspace and portable evidence; selective integration rather than rewrite.
- **Kabul:** Reference end-to-end demo; measured limits and support status; standalone modules still usable.
- **Durum:** planlandı; issue/PR ve kanıt bağlantısı tamamlandığında buraya eklenir.

## 5. Unity / Unreal bağlantısı için referans protokol (taslak)

İlk sürüm process-to-process localhost bağlantısı; render plugin şart değil. TCP reliable control/data, binary trace daha sonra. WebSocket yalnızca gerektiğinde viewer; UDP yalnızca kayıp toleranslı telemetry için, kontrol otoritesi değil. Yerel bağlantı varsayılan, uzaktan bağlantı için kimlik doğrulama, TLS veya güvenli tünel, explicit authorization. Keyfi komut/shell yok.

| Mesaj | Zorunlu alanlar | Kural |
|---|---|---|
| HELLO | protocol_major/minor, role, session_id, capabilities | major mismatch reject |
| PORTS | port_id, direction, type, unit, range, sample_period, frame | mapping explicit, dimensions checked |
| STEP | sequence, t_start_ns, dt_ns, inputs | monotonic, bounded, simulation only |
| STATE | sequence, t_ns, outputs, quality, model_id | timestamp validated; unknown propagated |
| EVENT | type, timestamp, detail | bounded payload |
| ACK / ERROR | sequence, status, code | errors visible; no hidden retry |
| PAUSE / RESUME / RESET | session, sequence, authorization | simulation scoped |
| STOP | session, reason | releases simulation session; not physical emergency stop |

Engine adapter maps SI meters/radians and explicit handedness/axis convention to native engine units. For UE conversion centimeters vs meters and axis mapping must be tested; Unity scales also explicitly configured. No mixed frames. A joint or actuator has limits, sign, control mode, and quality. Physics engine remains authoritative for plant state in engine mode; TRS remains authoritative for firmware. Sample project: PWM drives virtual DC motor, encoder generates pulses, firmware regulates speed, load disturbance applied, trace records setpoint/rpm/PWM, same firmware later validated on isolated physical bench if supported.

~~~mermaid
flowchart LR
    F["Firmware PIC/AVR/ARM"] --> M["Virtual MCU"]
    M --> C["TwinLink / port adapter"]
    C --> U["Unity Rigidbody / Unreal Chaos"]
    U --> S["Virtual encoder / IMU / range"]
    S --> C
    C --> M
    C --> R["Trace + evidence"]
~~~

Performance proposals, not existing measurements: 60 FPS presentation on reference desktop; simulation fixed step configurable (e.g. 1 ms plant step, MCU event scheduling independent); transport local p95 under 5 ms for small packets measured on named hardware, no hard deadline guarantee. Offline deterministic replay need not run at wall-clock speed. Profile CPU, RAM, event rate, queue depth and dropped samples. Reject incompatible units/schema. Never expose programmer commands through Worlds adapter.

## 6. Quality engineering, release gates and security

| Gate | Evidence required |
|---|---|
| G0 baseline | Repo branch SHA, Cargo version, reproducible build, feature matrix, test inventory |
| G1 technical alpha | Green Rust/PIC/AVR/desktop CI, tests for failure and compatibility, known issues |
| G2 bench | Named board/programmer/tool version, artifact hash, wiring checks, independent verify, measured traces |
| G3 user beta | External clean install, onboarding completion, explicit bug feedback and support docs |
| G4 commercial | Rights/license and tax/payment setup, truthful feature list, refund policy, real price test, support capacity |
| G5 stable | No known critical safety/data-loss defects, rollback, release artifact checksums, verified matrix, changelog |
| G6 scale | Demand metrics justify scope, maintenance budget, no active critical regressions |

Test pyramid: pure model/unit, property and fuzz of parser/import/IPC, golden compiler/HEX, adapter mocks, integration GUI workflows, device bench, end-to-end external users. Suggested release CI: fmt/check where introduced, clippy baseline gradually enforced, cargo test root and rs-code, pinned toolchains, Python verify_firmware, AVR build, Windows/Linux artifacts, dependency audit/SBOM. Do not silently remove legacy behavior to make tests green. Flaky tests tracked, not ignored without issue. No claims of coverage percentage without measurement. Use fixtures not real user paths/credentials. Third-party engine tests only where license and CI permit.

Threat model: untrusted .trs files, firmware, FMU/native libs, package/extensions, toolchain scripts, GitHub artifacts, local/remote IPC, serial input, AI suggestions. Validate path traversal/symlink, length and resource bounds, schema, capability, identity and signature. Default offline; telemetry opt-in; redact logs; clear permission prompts; no secrets in source/manifest/trace. Updates verify digest and signature if signing deployed; unsigned development build labeled. Protect user project data even if license expires. No unsupervised hardware operations. Use dependency licenses and contributor rights inventory; product owner's decision required before adopting a commercial license.

## 7. Commercial validation and scope discipline

| Test | Target (not forecast) | Decision |
|---|---|---|
| Interviews | 10 educators + 20 potential users | Identify actual repetitive problems and willingness to pay |
| Public beta | 50 signups / installations where measurable | Track activation and reasons for churn, not vanity counts |
| First useful session | 10 independent users complete supported lab | Fix onboarding before broadening targets |
| Paid pilot | 5 real individual purchases OR 1 institutional pilot | If absent after outreach, interview/refine price/scope before further R&D |
| Sustainability | Net receipts, support hours, refund rate and repeat use | Do not expand if marginal support exceeds benefit |

Candidate pricing experiments (not commitments): free basic build/editor; student $19/year, lab packs one-off, institution from $499/year, pro advanced instruments after qualification. Test local purchasing power and procurement; do not confuse annual contract receipts with monthly recurring cash. No payments accepted for promised alpha features without informed agreement and clear delivery/refund terms. Taxes, company setup, platform terms and third-party licenses need qualified review.

Personal academic constraints are not appropriate for public repository documentation. Team resource policy instead: one active release, explicit work-in-progress cap, weekly support and commercialization allocation; no large redesign before proof. First paid use is not gated on Unity, Unreal, ARM, SPICE, AI or cloud. Any feature not increasing activation, evidence, revenue, reliability or a validated long-term dependency stays in backlog. A release is closed after evidence and review; not after endless scope expansion.

## 8. Repeatable update workflow

~~~mermaid
flowchart TD
    A["Pick one named release from roadmap"] --> B["Issue: goal / scope / non-goals / acceptance"]
    B --> C["Baseline test and architecture check"]
    C --> D["Small changes + tests + docs"]
    D --> E["CI / local acceptance / bench as required"]
    E --> F{"Gates passed?"}
    F -->|No| G["Fix or mark unsupported; no release"]
    G --> D
    F -->|Yes| H["Version + changelog + artifact + rollback"]
    H --> I["User feedback / metrics"]
    I --> J{"Continue / pivot / stop?"}
    J --> A
~~~

For each PR: issue ID, exact baseline, touched modules, non-goals, compatibility and data migrations, threat/failure cases, tests actually executed + results, manual acceptance still pending, screenshots only if actual UI tested, docs/support matrix changes, version bump policy. Keep Turkish and English change notes consistent. Do not merge/claim passed CI before observed result. Do not count mocks as physical acceptance.

### First implementation queue (alpha.28)
- [ ] Resolve version discrepancy (root README vs Cargo/CHANGELOG) and add canonical roadmap link.
- [ ] Create capability matrix with provenance: implemented / CI exercised / manual sim / hardware verified / unsupported.
- [ ] Define doctor report model, redaction, read-only adapters and tests.
- [ ] Inventory third-party dependencies, binary distribution rights, course content, asset provenance; do not choose license automatically.
- [ ] Add release gate/checklist and baseline CI references; execute root/desktop tests in actual runner.
- [ ] Update EN/TR CHANGELOG with implemented changes only, then bump to alpha.28 when criteria pass.
- [ ] Prepare F887 bench evidence template for next release. Physical evidence owner must perform or provide real logs.

## 9. External technical references (candidate interfaces, not endorsements)

- Unity official native plugin overview: https://docs.unity.com/en-us/engine/6000.6/manual/programming-environment/plug-ins/native/overview
- Unreal official plugin API: https://dev.epicgames.com/documentation/en-us/unreal-engine/API/Plugins
- FMI standard: https://fmi-standard.org/ and https://fmi-standard.org/docs/3.0.1/
- Wokwi custom chip model reference: https://docs.wokwi.com/chips-api/getting-started
- Rust AVR target: https://doc.rust-lang.org/rustc/platform-support/avr-none.html
- AVR HAL: https://github.com/Rahix/avr-hal
- Existing technical sources: [hardware validation](hardware-validation.md), [verification](verification.md), [IDE docs](../rs-code/README.md), [changelog](../rs-code/CHANGELOG.md), [virtual lab](../rs-code/docs/virtual-circuit-lab.md), [Proteus automation](../rs-code/docs/proteus-automation.md).

Before implementing an adapter pin exact supported versions, review licensing and official API docs, and document integration constraints. No affiliation or endorsement with third parties implied.

### CEP-04B doğrulama kaydı (2026-12-08)
Beta.2.9 kesin commit dört CI akışından geçti. Beta.2.10 bağımsız Timer2/PWM model denetimi adaydır; fiziksel ve ticari kapılar açık kalır. Ayrıntılar compiler-core-roadmap.md.

CEP-04B CI düzeltmesi: ilk aday RustPIC/Linux/Windows testleri flash sınırını aşan gözlem fixture'ı nedeniyle başarısız oldu; AVR başarılı. Test PC'siyle sınırlı NOP penceresi yeniden kullanılır, matris korunur. Yeni CI bekleniyor.

CEP-04C1 (2026-12-08): Beta.2.10 düzeltmesi dört CI akışından geçti. Dahili saatli F887 Timer1 modeli beta.2.11 adayı; Timer0 ayrı adım, fiziksel ve ticari kapılar açık. Ayrıntılar compiler-core-roadmap.md.


## CEP-04C2 — Timer0 (beta.2.12 candidate)

PIC16F887 internal instruction-clock Timer0 only: OPTION_REG reset 0xff, bank 0/2 TMR0 and bank 1/3 OPTION_REG aliases, prescale 2–256 or bypass, sticky T0IF, two cycles inhibited after counter write (plus write cycle in boundary model). OPTION_REG writes reset modeled prescaler phase. External T0CKI, WDT, interrupt dispatch and silicon timing excluded. Four regression definitions; exact candidate CI pending. Beta.2.11 all four CI passed.
