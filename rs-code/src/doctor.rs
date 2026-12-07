//! Explicit, offline installation inventory. No process launch, serial open,
//! target access, tool installation, shell, network request or file writes.
//! Presence is not compatibility, authenticity, or hardware qualification.
use eframe::egui;
use serde::Serialize;
use std::{fs, path::{Path, PathBuf}, sync::mpsc, time::Duration};

const PATH_LIMIT: usize = 128;
#[cfg(windows)]
const IPE_LIMIT: usize = 64;
const SCHEMA: u8 = 1;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum State { Embedded, Candidate, Missing, Unusable, Incomplete, NotApplicable }
impl State {
    fn label(self, tr: bool) -> &'static str {
        match (self, tr) {
            (Self::Embedded,false)=>"Embedded", (Self::Embedded,true)=>"Gömülü",
            (Self::Candidate,false)=>"Candidate found", (Self::Candidate,true)=>"Aday bulundu",
            (Self::Missing,false)=>"Not found in scanned locations", (Self::Missing,true)=>"Taranan yerlerde bulunamadı",
            (Self::Unusable,false)=>"Unusable candidate", (Self::Unusable,true)=>"Kullanılamaz aday",
            (Self::Incomplete,false)=>"Scan incomplete", (Self::Incomplete,true)=>"Tarama eksik",
            (Self::NotApplicable,false)=>"Not applicable", (Self::NotApplicable,true)=>"Uygulanamaz",
        }
    }
}
#[derive(Debug, Serialize)]
struct Check { id: &'static str, state: State }
#[derive(Debug, Serialize)]
struct Report {
    schema_version: u8,
    ide_version: &'static str,
    rustpic_version: &'static str,
    os: &'static str,
    arch: &'static str,
    scan_mode: &'static str,
    path_entries_scanned: usize,
    path_scan_incomplete: bool,
    checks: Vec<Check>,
}
impl Report {
    fn json(&self) -> Result<String, serde_json::Error> { serde_json::to_string_pretty(self) }
}

const TOOLS: &[(&str, &str)] = &[
    ("rustc","rustc"), ("cargo","cargo"), ("rustup","rustup"),
    ("avr_gcc","avr-gcc"), ("avr_objcopy","avr-objcopy"),
    ("avrdude","avrdude"), ("simavr","simavr"),
];

fn candidate(path: &Path) -> State {
    match fs::metadata(path) {
        Ok(m) if !m.is_file() || m.len() == 0 => State::Unusable,
        Ok(m) => {
            #[cfg(unix)]
            { use std::os::unix::fs::PermissionsExt; if m.permissions().mode() & 0o111 == 0 { return State::Unusable; } }
            #[cfg(not(unix))]
            let _ = m;
            State::Candidate
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => State::Missing,
        Err(_) => State::Incomplete,
    }
}

fn names(exe: &str, windows: bool) -> Vec<String> {
    if windows { vec![format!("{exe}.exe")] } else { vec![exe.to_owned()] }
}

fn path_dirs(value: Option<&std::ffi::OsStr>) -> (Vec<PathBuf>, bool) {
    let Some(value) = value else { return (Vec::new(), false) };
    let mut paths = Vec::new();
    let mut incomplete = false;
    for (i, p) in std::env::split_paths(value).enumerate() {
        if i >= PATH_LIMIT { incomplete = true; break; }
        // Never resolve relative or empty entries against a user project.
        if !p.is_absolute() { incomplete = true; continue; }
        paths.push(p);
    }
    (paths, incomplete)
}

fn find_tool(dirs: &[PathBuf], incomplete: bool, exe: &str, windows: bool) -> State {
    let mut uncertain = incomplete;
    for dir in dirs {
        for name in names(exe, windows) {
            match candidate(&dir.join(name)) {
                State::Missing => {},
                State::Incomplete => uncertain = true,
                // Report the first usable-looking or malformed candidate in scan order.
                state => return state,
            }
        }
    }
    if uncertain { State::Incomplete } else { State::Missing }
}

#[cfg(windows)]
fn ipe_check(dirs: &[PathBuf], incomplete: bool) -> State {
    let path = find_tool(dirs, incomplete, "ipecmd", true);
    if path == State::Candidate { return path; }
    let mut bad = path == State::Unusable;
    let mut uncertain = path == State::Incomplete;
    let mut remaining = IPE_LIMIT;
    for key in ["ProgramFiles", "ProgramFiles(x86)", "ProgramW6432"] {
        let Some(root) = std::env::var_os(key).map(PathBuf::from) else { continue };
        if !root.is_absolute() { uncertain = true; continue; }
        let entries = match fs::read_dir(root.join("Microchip/MPLABX")) {
            Ok(v) => v,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(_) => { uncertain = true; continue; }
        };
        for entry in entries {
            if remaining == 0 { uncertain = true; break; }
            remaining -= 1;
            let Ok(entry) = entry else { uncertain = true; continue };
            for rel in ["mplab_platform/mplab_ipe/ipecmd.exe",
                "mplab_platform/mplab_ipe/bin/ipecmd.exe","mplab_platform/bin/ipecmd.exe",
                "mplab_ipe/ipecmd.exe","mplab_ipe/bin/ipecmd.exe",
                "mplabx_ipe/ipecmd.exe","mplab_ide/bin/ipecmd.exe"] {
                match candidate(&entry.path().join(rel)) {
                    State::Candidate => return State::Candidate,
                    State::Unusable => bad = true,
                    State::Incomplete => uncertain = true,
                    _ => {}
                }
            }
        }
    }
    if bad { State::Unusable } else if uncertain { State::Incomplete } else { State::Missing }
}
#[cfg(not(windows))]
fn ipe_check(_: &[PathBuf], _: bool) -> State { State::NotApplicable }

fn scan() -> Report {
    let (dirs, incomplete) = path_dirs(std::env::var_os("PATH").as_deref());
    let mut checks = vec![Check { id: "rustpic", state: State::Embedded }];
    for &(id, exe) in TOOLS {
        checks.push(Check { id, state: find_tool(&dirs, incomplete, exe, cfg!(windows)) });
    }
    checks.push(Check { id: "ipecmd", state: ipe_check(&dirs, incomplete) });
    Report { schema_version: SCHEMA, ide_version: crate::project::IDE_VERSION,
        rustpic_version: rustpic::VERSION, os: std::env::consts::OS,
        arch: std::env::consts::ARCH, scan_mode: "metadata_only",
        path_entries_scanned: dirs.len(), path_scan_incomplete: incomplete, checks }
}

#[derive(Default)]
pub struct View {
    job: Option<mpsc::Receiver<Report>>,
    report: Option<Report>,
    failed: bool,
}
impl View {
    pub fn ui(&mut self, ui: &mut egui::Ui, tr: bool) {
        let t = |en,tr_text| crate::loc(tr,en,tr_text);
        if let Some(job) = &self.job {
            match job.try_recv() {
                Ok(report) => { self.report = Some(report); self.job = None; }
                Err(mpsc::TryRecvError::Disconnected) => { self.failed = true; self.job = None; }
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        ui.heading(t("Product Doctor", "Ürün teşhis merkezi"));
        ui.label(t("Offline, read-only installation inventory. No tools are executed; no devices are opened. A candidate does not establish compatibility or trust.",
            "Çevrimdışı, salt okunur kurulum envanteri. Araç çalıştırılmaz, cihaz açılmaz. Aday bulunması uyumluluk veya güvenilirlik kanıtı değildir."));
        ui.horizontal_wrapped(|ui| {
            if ui.add_enabled(self.job.is_none(),egui::Button::new(t("Scan installation","Kurulumu tara"))).clicked() {
                self.report = None; self.failed = false;
                let (tx,rx) = mpsc::channel();
                match std::thread::Builder::new().name("trs-doctor".into()).spawn(move || { let _ = tx.send(scan()); }) {
                    Ok(_) => self.job = Some(rx),
                    Err(_) => self.failed = true,
                }
            }
            if self.job.is_some() { ui.spinner(); ui.ctx().request_repaint_after(Duration::from_millis(150)); }
        });
        if self.failed { ui.colored_label(ui.visuals().error_fg_color,t("Scan worker failed; retry manually.","Tarama işçisi başarısız; elle yeniden dene.")); }
        if let Some(report) = &self.report {
            ui.separator();
            ui.label(format!("RS Code {} · RustPIC {} · {}/{}",report.ide_version,report.rustpic_version,report.os,report.arch));
            egui::Grid::new("doctor_checks").striped(true).num_columns(2).show(ui,|ui| {
                for check in &report.checks {
                    ui.monospace(check.id);
                    ui.label(check.state.label(tr));
                    ui.end_row();
                }
            });
            if report.path_scan_incomplete { ui.weak(t("Some PATH entries were skipped or the scan limit was reached.","Bazı PATH girdileri atlandı veya tarama sınırına ulaşıldı.")); }
            ui.label(t("For AVR, separately verify nightly, rust-src, AVR libc and the tool versions in Toolchains. PICkit identity, wiring, voltage and independent verify remain mandatory in Programmer.",
                "AVR için nightly, rust-src, AVR libc ve araç sürümlerini Araç zincirleri bölümünde ayrıca doğrula. PICkit kimliği, bağlantı, gerilim ve bağımsız doğrulama Programlayıcıda zorunlu kalır."));
            if ui.button(t("Copy privacy-minimized JSON report","Kişisel verileri azaltılmış JSON raporunu kopyala")).clicked() {
                match report.json() { Ok(json) => ui.ctx().copy_text(json), Err(_) => self.failed = true }
            }
            ui.small(t("Report contains fixed tool IDs, states, OS/architecture, versions and scan counts; no paths, port IDs, project data or raw output. Review before sharing.",
                "Rapor sabit araç kimlikleri, durumlar, işletim sistemi/mimari, sürümler ve tarama sayıları içerir; dosya yolu, port kimliği, proje verisi ve ham çıktı içermez. Paylaşmadan önce incele."));
        }
        ui.separator();
        ui.heading(t("Support status","Destek durumu"));
        for (en,tr_text) in [
            ("PIC16F887: native build and limited digital simulation; physical qualification pending.","PIC16F887: native derleme ve sınırlı dijital simülasyon; fiziksel yeterlilik bekliyor."),
            ("Other eight classic PIC profiles: experimental; separate Bench Studio evidence drafts; no physical qualification claim.","Diğer sekiz klasik PIC profili: deneysel; ayrı Bench Studio kanıt taslakları; fiziksel yeterlilik iddiası yok."),
            ("Uno R3 / Nano Classic: experimental AVR adapter; physical upload pending.","Uno R3 / Nano Classic: deneysel AVR adaptörü; fiziksel yükleme doğrulaması bekliyor."),
            ("Proteus / PICkit: experimental external-tool integration; local validation needed.","Proteus / PICkit: deneysel dış araç entegrasyonu; yerel doğrulama gerekli."),
            ("Analog electrical solver, ARM, ESP32, RP2040 and game engine bridges: not supported yet.","Analog elektrik çözücüsü, ARM, ESP32, RP2040 ve oyun motoru köprüleri henüz desteklenmiyor."),
        ] { ui.label(t(en,tr_text)); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn executable(path: &Path) {
        fs::write(path, b"fixture, never executed").unwrap();
        #[cfg(unix)] { use std::os::unix::fs::PermissionsExt; fs::set_permissions(path, fs::Permissions::from_mode(0o700)).unwrap(); }
    }
    #[test] fn missing_and_incomplete_distinguished() {
        let d=tempfile::tempdir().unwrap();
        let dirs=vec![d.path().to_owned()];
        assert_eq!(find_tool(&dirs,false,"probe",false),State::Missing);
        assert_eq!(find_tool(&dirs,true,"probe",false),State::Incomplete);
    }
    #[test] fn detects_empty_and_non_file_candidates() {
        let d=tempfile::tempdir().unwrap();
        fs::write(d.path().join("probe"),b"").unwrap();
        assert_eq!(candidate(&d.path().join("probe")),State::Unusable);
        assert_eq!(candidate(d.path()),State::Unusable);
    }
    #[test] fn finds_candidate_without_launching_and_preserves_order() {
        let a=tempfile::tempdir().unwrap(); let b=tempfile::tempdir().unwrap();
        let name="probe.exe"; executable(&b.path().join(name));
        let dirs=vec![a.path().to_owned(),b.path().to_owned()];
        assert_eq!(find_tool(&dirs,false,"probe",true),State::Candidate);
        fs::write(a.path().join(name),b"").unwrap();
        assert_eq!(find_tool(&dirs,false,"probe",true),State::Unusable);
    }
    #[cfg(unix)]
    #[test] fn non_executable_is_unusable() {
        use std::os::unix::fs::PermissionsExt;
        let d=tempfile::tempdir().unwrap(); let p=d.path().join("tool");
        fs::write(&p,b"fixture").unwrap(); fs::set_permissions(&p,fs::Permissions::from_mode(0o600)).unwrap();
        assert_eq!(candidate(&p),State::Unusable);
    }
    #[test] fn path_limit_and_relative_entries() {
        let d=tempfile::tempdir().unwrap();
        let value=std::env::join_paths(std::iter::once(PathBuf::from("relative")).chain(std::iter::repeat(d.path().to_owned()).take(PATH_LIMIT+5))).unwrap();
        let (dirs,incomplete)=path_dirs(Some(&value));
        assert!(incomplete); assert_eq!(dirs.len(),PATH_LIMIT-1);
        assert!(dirs.iter().all(|p|p.is_absolute()));
    }
    #[test] fn report_schema_contains_no_paths_or_raw_logs() {
        let report=Report{schema_version:SCHEMA,ide_version:"test",rustpic_version:"test",os:"test",arch:"test",
            scan_mode:"metadata_only",path_entries_scanned:1,path_scan_incomplete:false,
            checks:vec![Check{id:"rustc",state:State::Candidate}]};
        let json:serde_json::Value=serde_json::from_str(&report.json().unwrap()).unwrap();
        let obj=json.as_object().unwrap();
        assert_eq!(obj.len(),9);
        assert_eq!(json["checks"][0]["state"],"candidate");
        assert_eq!(json["checks"][0].as_object().unwrap().len(),2);
        for key in ["path","username","logs","serial_ports","project","environment"] { assert!(!obj.contains_key(key)); }
    }
}
