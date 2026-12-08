use super::*;

#[test]
fn viewport_project_form_acceptance() {
    for (w, h, font, tr) in [
        (540., 360., 22., true),
        (640., 400., 22., false),
        (850., 560., 18., true),
        (1280., 720., 14., false),
    ] {
        let ctx = egui::Context::default();
        let mut ide = Ide::new(&eframe::CreationContext::_new_kittest(ctx.clone()));
        ide.settings.turkish = tr;
        ide.settings.ui_font_size = font;
        ide.apply_theme(&ctx);
        ide.new_project = true;
        let mut visible = false;
        for frame in 0..40 {
            let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(w, h));
            let events = if frame > 3 {
                vec![
                    egui::Event::PointerMoved(screen.center()),
                    egui::Event::MouseWheel {
                        unit: egui::MouseWheelUnit::Point,
                        delta: egui::vec2(0., -120.),
                        modifiers: egui::Modifiers::NONE,
                    },
                ]
            } else {
                vec![]
            };
            let output = ctx.run(
                egui::RawInput {
                    screen_rect: Some(screen),
                    time: Some(frame as f64 / 30.),
                    events,
                    ..Default::default()
                },
                |ctx| ide.dialogs(ctx),
            );
            for clipped in output.shapes {
                if let egui::Shape::Text(text) = clipped.shape {
                    if text.galley.job.text
                        == loc(tr, "Create and open project", "Projeyi oluştur ve aç")
                    {
                        let rect = egui::Rect::from_min_size(text.pos, text.galley.size());
                        visible |=
                            screen.contains_rect(rect) && clipped.clip_rect.contains_rect(rect);
                    }
                }
            }
        }
        assert!(visible, "{w}×{h} font={font} tr={tr} submit clipped");
    }
}
#[test]
fn compact_window_bounds_acceptance() {
    for w in [540., 850., 1280.] {
        let h = if w == 540. {
            360.
        } else if w == 850. {
            560.
        } else {
            720.
        };
        for (action, title) in [
            (Action::NewProject, "Create a new project"),
            (Action::About, "About RS Code"),
            (Action::Devices, "Device catalog"),
            (Action::Extensions, "Extension manager"),
            (Action::Debug, "RS Simulator Studio"),
            (Action::Programmer, "Device programmer"),
            (Action::Market, "RS Extension Library"),
            (Action::Assistant, "RS Intelligence"),
        ] {
            let ctx = egui::Context::default();
            let mut ide = Ide::new(&eframe::CreationContext::_new_kittest(ctx.clone()));
            ide.settings.ui_font_size = 22.;
            ide.settings.turkish = false;
            ide.apply_theme(&ctx);
            ide.action(action);
            let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(w, h));
            for _ in 0..6 {
                let _ = ctx.run(
                    egui::RawInput {
                        screen_rect: Some(screen),
                        ..Default::default()
                    },
                    |ctx| {
                        ide.dialogs(ctx);
                        ide.tools_windows(ctx);
                        ide.suite_windows(ctx);
                    },
                );
            }
            let rect = ctx.memory(|m| m.area_rect(egui::Id::new(title))).unwrap();
            assert!(
                screen.expand(2.).contains_rect(rect),
                "{w}×{h} {title}: {rect:?}"
            );
        }
    }
}
