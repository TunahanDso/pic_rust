//! Offline archive backed by the canonical bilingual changelogs.
use eframe::egui;
use semver::Version;
const EN: &str = include_str!("../CHANGELOG.md");
const TR: &str = include_str!("../CHANGELOG.tr.md");

#[derive(Debug)]
struct Entry<'a> { heading: &'a str, version: Version, candidate: bool, body: String }
fn entries(text: &str) -> Vec<Entry<'_>> {
    let mut out: Vec<Entry<'_>> = Vec::new();
    for line in text.lines() {
        if let Some(heading) = line.strip_prefix("## ") {
            if let Some(version) = heading.split_whitespace().next().and_then(|s|Version::parse(s).ok()) {
                out.push(Entry { heading, version, candidate: heading.ends_with("[candidate]"), body: String::new() });
            }
        } else if let Some(last) = out.last_mut() {
            last.body.push_str(line); last.body.push('\n');
        }
    }
    out.sort_by(|a,b|b.version.cmp(&a.version));
    out
}
#[derive(Clone,Copy,PartialEq,Eq,Default)]
enum Filter { #[default] All, Preview, Stable, Candidate }
impl Filter {
    fn matches(self, e: &Entry<'_>) -> bool {
        match self {
            Self::All => true, Self::Preview => !e.candidate && !e.version.pre.is_empty(),
            Self::Stable => !e.candidate && e.version.pre.is_empty(), Self::Candidate => e.candidate,
        }
    }
}
#[derive(Default)]
pub struct View { query: String, filter: Filter }
impl View {
    pub fn ui(&mut self, ui: &mut egui::Ui, tr: bool) {
        let t = |en,tr_text| crate::loc(tr,en,tr_text);
        let source = if tr { TR } else { EN };
        let versions = entries(source);
        let installed = Version::parse(crate::project::IDE_VERSION).ok();
        ui.heading(t("Release archive","Sürüm güncelleme arşivi"));
        ui.label(format!("{}: {} · {}: {}",t("This build","Bu derleme"),crate::project::IDE_VERSION,t("Recorded versions","Kayıtlı sürümler"),versions.len()));
        ui.small(t("Offline history bundled with this build. Candidate entries describe committed work awaiting acceptance, not released or verified builds. Historical entries are the recorded notes, not a complete Git log.",
            "Bu derlemeyle paketlenen çevrimdışı geçmiş. Aday kayıtlar kabul bekleyen kod değişiklikleridir; yayımlanmış veya doğrulanmış sürümler değildir. Geçmiş kayıtlar mevcut sürüm notlarıdır, tüm Git geçmişi değildir."));
        ui.horizontal_wrapped(|ui| {
            ui.add(egui::TextEdit::singleline(&mut self.query).hint_text(t("Search version or change…","Sürüm veya değişiklik ara…")).desired_width(260.));
            if ui.small_button(t("Clear","Temizle")).clicked() { self.query.clear(); self.filter=Filter::All; }
            if ui.button(t("Copy full archive","Tüm arşivi kopyala")).clicked() { ui.ctx().copy_text(source.to_owned()); }
            ui.hyperlink_to(t("Repository history","Repo geçmişi"),"https://github.com/TunahanDso/pic_rust/commits/feature/device-lab-encyclopedia");
        });
        ui.horizontal_wrapped(|ui| {
            for (filter,label) in [(Filter::All,t("All","Tümü")),(Filter::Preview,t("Preview","Önizleme")),
                (Filter::Stable,t("Non-prerelease","Ön sürüm olmayan")),(Filter::Candidate,t("Candidates","Adaylar"))] {
                ui.selectable_value(&mut self.filter,filter,label);
            }
        });
        let q=self.query.trim().to_lowercase();
        let mut count=0;
        for e in versions.iter().filter(|e|self.filter.matches(e) &&
            (q.is_empty() || e.heading.to_lowercase().contains(&q) || e.body.to_lowercase().contains(&q))) {
            count+=1;
            let current=installed.as_ref()==Some(&e.version);
            let state=if e.candidate && current {t("Current candidate build — acceptance pending","Mevcut aday derleme — kabul bekliyor")}
                else if e.candidate {t("Candidate — acceptance pending","Aday — kabul bekliyor")}
                else if current {t("Current build","Mevcut derleme")}
                else if !e.version.pre.is_empty() {t("Historical preview","Geçmiş önizleme")}
                else {t("Historical version","Geçmiş sürüm")};
            ui.separator();
            egui::CollapsingHeader::new(format!("{} · {}",e.version,state))
                .id_salt(("release_archive",e.heading))
                .default_open(count==1 || !q.is_empty())
                .show(ui,|ui| {
                    for line in e.body.lines() {
                        if !line.trim().is_empty() { ui.label(line); }
                    }
                    if ui.small_button(t("Copy this version","Bu sürümü kopyala")).clicked() {
                        ui.ctx().copy_text(format!("## {}\n{}",e.heading,e.body));
                    }
                });
        }
        if count==0 { ui.weak(t("No matching recorded changes.","Eşleşen kayıtlı değişiklik yok.")); }
        ui.small(format!("{}: {count}",t("Matching entries","Eşleşen kayıt")));
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn bilingual_history_matches() {
        let a=entries(EN); let b=entries(TR);
        assert_eq!(a.iter().map(|x|x.heading).collect::<Vec<_>>(),b.iter().map(|x|x.heading).collect::<Vec<_>>());
        assert!(a.len()>=24);
        assert!(a.windows(2).all(|p|p[0].version>p[1].version));
        assert!(a.iter().chain(b.iter()).all(|x|!x.body.trim().is_empty()));
        let installed=Version::parse(crate::project::IDE_VERSION).unwrap();
        assert!(a.iter().any(|x|x.version==installed));
    }
    #[test] fn semantic_order_and_candidate_filter() {
        let a=entries("## 5.0.0-alpha.9\nold\n## 5.0.0-alpha.10 [candidate]\nnew\n## 4.0.0\nstable");
        assert_eq!(a[0].version.to_string(),"5.0.0-alpha.10");
        assert!(Filter::Candidate.matches(&a[0]));
        assert!(!Filter::Preview.matches(&a[0]));
        assert!(Filter::Preview.matches(&a[1]));
        assert!(Filter::Stable.matches(&a[2]));
    }
}
