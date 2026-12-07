use eframe::egui::{self, pos2, vec2, Stroke, Ui};

#[derive(Clone, Copy)]
pub enum Icon { Build, Run, Upload, Monitor, Search, Step, Pause, Reset, Load, Settings, Refresh, Remove }

/// Draw in logical points so that the same glyph stays crisp at each desktop DPI.
pub fn button(ui: &mut Ui, icon: Icon, label: &str, enabled: bool) -> bool {
    let response = ui.add_enabled(enabled, egui::Button::new("").frame(false).min_size(vec2(30.,28.)));
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled,label));
    let origin=response.rect.center()-vec2(9.,9.);
    let pt=|x:f32,y:f32|pos2(origin.x+x,origin.y+y);
    let color=if enabled {ui.style().interact(&response).fg_stroke.color} else {ui.visuals().weak_text_color()};
    let stroke=Stroke::new(1.8_f32,color);
    let painter=ui.painter();
    let path=|pts:&[(f32,f32)]|{painter.add(egui::Shape::line(pts.iter().map(|&(x,y)|pt(x,y)).collect(),stroke));};
    match icon {
        Icon::Build=>{path(&[(2.,16.),(11.,7.)]);path(&[(7.,4.),(10.,1.),(17.,8.),(14.,11.),(7.,4.)]);}
        Icon::Run|Icon::Step=>{path(&[(4.,2.),(14.,9.),(4.,16.),(4.,2.)]);if matches!(icon,Icon::Step){path(&[(16.,2.),(16.,16.)]);}}
        Icon::Pause=>{path(&[(6.,2.),(6.,16.)]);path(&[(12.,2.),(12.,16.)]);}
        Icon::Upload|Icon::Load=>{let up=matches!(icon,Icon::Upload);let (tip,tail)=if up{(2.,11.)}else{(11.,2.)};path(&[(9.,tail),(9.,tip)]);path(&[(5.,(tip+tail)/2.),(9.,tip),(13.,(tip+tail)/2.)]);path(&[(2.,12.),(2.,16.),(16.,16.),(16.,12.)]);}
        Icon::Monitor=>path(&[(1.,10.),(5.,10.),(7.,3.),(10.,15.),(12.,8.),(17.,8.)]),
        Icon::Search=>{painter.circle_stroke(pt(7.,7.),5.,stroke);path(&[(11.,11.),(17.,17.)]);}
        Icon::Refresh|Icon::Reset=>{path(&[(2.,8.),(4.,4.),(9.,2.),(14.,4.),(16.,9.),(14.,14.),(9.,16.),(5.,15.)]);path(&[(2.,2.),(2.,8.),(8.,8.)]);}
        Icon::Settings=>{for (y,x) in [(4.,6.),(9.,13.),(14.,5.)]{path(&[(1.,y),(17.,y)]);painter.circle_filled(pt(x,y),2.4,color);}}
        Icon::Remove=>{path(&[(2.,4.),(16.,4.)]);path(&[(5.,6.),(6.,16.),(13.,16.),(14.,6.)]);path(&[(7.,2.),(11.,2.)]);}
    }
    response.on_hover_text(label).on_disabled_hover_text(label).clicked()
}
