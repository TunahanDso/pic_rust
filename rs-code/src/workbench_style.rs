//! Shared desktop workbench styling. Uses native egui widgets and keeps keyboard focus.
use eframe::egui::{self,Color32,RichText,Stroke,Ui};
pub fn chrome(v:&mut egui::Visuals,tunix:bool,high_contrast:bool){
    if tunix {
        v.panel_fill=Color32::from_rgb(27,29,33);
        v.window_fill=Color32::from_rgb(34,37,42);
        v.extreme_bg_color=Color32::from_rgb(21,23,26);
        v.faint_bg_color=Color32::from_rgb(31,34,39);
        v.selection.bg_fill=Color32::from_rgb(46,75,103);
        v.selection.stroke=Stroke::new(1.0,Color32::from_rgb(221,236,252));
        v.hyperlink_color=Color32::from_rgb(142,187,231);
        v.widgets.noninteractive.bg_stroke=Stroke::new(1.0,Color32::from_rgb(53,57,63));
        v.widgets.inactive.bg_fill=Color32::from_rgb(41,44,49);
        v.widgets.inactive.weak_bg_fill=v.widgets.inactive.bg_fill;
        v.widgets.inactive.bg_stroke=Stroke::new(1.0,Color32::from_rgb(62,67,74));
        v.widgets.hovered.bg_fill=Color32::from_rgb(51,56,64);
        v.widgets.hovered.weak_bg_fill=v.widgets.hovered.bg_fill;
        v.widgets.active.bg_fill=Color32::from_rgb(57,78,99);
        v.widgets.active.weak_bg_fill=v.widgets.active.bg_fill;
    }
    if !high_contrast {
        for w in [&mut v.widgets.noninteractive,&mut v.widgets.inactive,&mut v.widgets.hovered,&mut v.widgets.active,&mut v.widgets.open] {
            w.corner_radius=egui::CornerRadius::same(4);
        }
        v.window_corner_radius=egui::CornerRadius::same(8);
    }
}
pub fn section(ui:&mut Ui,label:&str){
    ui.add_space(8.);
    ui.label(RichText::new(label).small().strong().weak());
    ui.add_space(3.);
}
pub fn row(ui:&mut Ui,label:impl Into<egui::WidgetText>)->egui::Response{
    ui.add_sized([ui.available_width().max(0.),ui.spacing().interact_size.y],
        egui::Button::new(label).frame(false))
}
pub fn short_path(value:&str)->String{
    let mut chars=value.chars().rev().take(70).collect::<Vec<_>>();
    if value.chars().count()<=70{return value.to_owned();}
    chars.reverse();format!("…{}",chars.into_iter().collect::<String>())
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn unicode_path_shortening(){
        assert_eq!(short_path("src/main.rs"),"src/main.rs");
        let s=format!("{}/main.rs","ü".repeat(100));let out=short_path(&s);
        assert!(out.starts_with('…')&&out.ends_with("/main.rs"));assert_eq!(out.chars().count(),71);
    }
}

/// Leave room for title bars, borders and scroll bars at the current DPI.
pub fn window<'a>(ctx: &egui::Context, title: impl Into<egui::WidgetText>) -> egui::Window<'a> {
    let screen = ctx.screen_rect();
    let body = (screen.size() - egui::vec2(32., 72.)).max(egui::vec2(1., 1.));
    egui::Window::new(title)
        .constrain_to(screen)
        .min_size(body.min(egui::vec2(160., 60.)))
        .max_size(body)
        .hscroll(screen.width() < 760.)
        .vscroll(true)
}

pub fn output_panel(ctx: &egui::Context, preferred: &mut f32, hint: &str, contents: impl FnOnce(&mut Ui)) {
    let available = ctx.available_rect().height();
    let max = (available * 0.7).max(1.);
    let min = 88_f32.min(max);
    let height = preferred.clamp(min, max);
    egui::TopBottomPanel::bottom("console").exact_height(height).show(ctx, |ui| {
        let (rect, grip) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 12.), egui::Sense::drag());
        let grip = grip.on_hover_cursor(egui::CursorIcon::ResizeVertical).on_hover_text(hint);
        let center = rect.center();
        ui.painter().hline(center.x-22. ..=center.x+22., center.y, Stroke::new(2., ui.style().interact(&grip).fg_stroke.color));
        if grip.dragged() {
            // Apply pointer motion once per frame. Preserve the user's preferred
            // height when only the viewport or DPI changes.
            *preferred = (height - grip.drag_delta().y).clamp(min, max);
            ctx.request_repaint();
        }
        contents(ui);
    });
}

#[cfg(test)]
mod viewport_tests {
    use super::*;
    use egui::{Event, Modifiers, PointerButton, Pos2, RawInput, Rect};

    #[test]
    fn empty_output_drag_expands_and_shrinks_and_preserves_editor_room() {
        let ctx = egui::Context::default();
        let mut preferred = 140.;
        let mut frame = |height, events| {
            let mut top = 0.;
            let input = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(640., height))),
                events,
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| {
                output_panel(ctx, &mut preferred, "Resize", |_| {});
                top = ctx.available_rect().bottom();
                egui::CentralPanel::default().show(ctx, |_| {});
            });
            top
        };
        let start = frame(560., vec![]);
        let pos = egui::pos2(320.,start+8.);
        let press = |pos,pressed| Event::PointerButton{pos,button:PointerButton::Primary,pressed,modifiers:Modifiers::NONE};
        frame(560.,vec![Event::PointerMoved(pos),press(pos,true)]);
        let up = pos-egui::vec2(0.,90.);
        frame(560.,vec![Event::PointerMoved(up)]);
        let expanded = frame(560.,vec![]);
        assert!(expanded < start-60., "{start} → {expanded}");
        frame(560.,vec![Event::PointerMoved(pos)]);
        let reduced = frame(560.,vec![press(pos,false)]);
        assert!(reduced > expanded+60.);
        assert!(frame(280.,vec![]) >= 80.);
    }
}
