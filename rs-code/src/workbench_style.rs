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
