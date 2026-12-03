use eframe::egui;
use std::{
    sync::mpsc::{self, Receiver},
    time::Duration,
};
#[derive(Default)]
pub struct Account {
    code: String,
    name: Option<String>,
    status: String,
    job: Option<Receiver<Result<String, String>>>,
}
impl Account {
    pub fn show(&mut self, ui: &mut egui::Ui, tr: bool) {
        let t = |en, tr_text| crate::loc(tr, en, tr_text);
        ui.heading(t("YTÜ CORE account", "YTÜ CORE hesabı"));
        if let Some(name) = &self.name {
            ui.label(name);
            if ui.button(t("Sign out", "Oturumu kapat")).clicked() {
                self.name = None;
                self.status.clear();
            }
            return;
        }
        ui.hyperlink_to(
            t(
                "Get a sign-in code from CORE Portal",
                "CORE Portal’dan giriş kodu al",
            ),
            "https://ytucore.com/portal/tunix",
        );
        ui.horizontal_wrapped(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.code)
                    .password(true)
                    .char_limit(40)
                    .hint_text(t("One-time code", "Tek kullanımlık kod")),
            );
            let valid = self.code.trim().len() == 32
                && self.code.trim().bytes().all(|b| b.is_ascii_hexdigit());
            if ui
                .add_enabled(
                    valid && self.job.is_none(),
                    egui::Button::new(t("Sign in", "Giriş yap")),
                )
                .clicked()
            {
                let code = std::mem::take(&mut self.code);
                self.status.clear();
                let (tx, rx) = mpsc::channel();
                self.job = Some(rx);
                std::thread::spawn(move || {
                    let agent = ureq::AgentBuilder::new()
                        .redirects(0)
                        .timeout(Duration::from_secs(15))
                        .build();
                    let result = agent
                        .post("https://ytucore.com/api/tunix/exchange")
                        .set(
                            "Authorization",
                            &format!("Bearer {}", code.trim().to_ascii_lowercase()),
                        )
                        .call()
                        .map_err(|e| match e {
                            ureq::Error::Status(401, _) => {
                                "Invalid or expired code / Geçersiz veya süresi dolmuş kod"
                                    .to_owned()
                            }
                            _ => "CORE Portal unavailable / CORE Portal’a ulaşılamadı".into(),
                        })
                        .and_then(|r| {
                            #[derive(serde::Deserialize)]
                            struct Profile {
                                name: String,
                            }
                            r.into_json::<Profile>()
                                .map(|p| p.name)
                                .map_err(|_| "Invalid CORE response / Geçersiz CORE yanıtı".into())
                        });
                    let _ = tx.send(result);
                });
            }
        });
        if let Some(rx) = &self.job {
            match rx.try_recv() {
                Ok(result) => {
                    self.job = None;
                    match result {
                        Ok(name) => self.name = Some(name),
                        Err(e) => self.status = e,
                    }
                    ui.ctx().request_repaint();
                }
                Err(mpsc::TryRecvError::Empty) => {
                    ui.spinner();
                    ui.ctx().request_repaint_after(Duration::from_millis(120));
                }
                Err(_) => {
                    self.job = None;
                    self.status = "Connection closed".into();
                }
            }
        }
        if !self.status.is_empty() {
            ui.label(&self.status);
        }
    }
}
