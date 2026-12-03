use super::*;
use std::collections::HashMap;

#[test]
fn small_inspector_keeps_navigation_visible_and_accepts_porta_input() {
    let ctx=egui::Context::default();
    let mut ide=Ide::new(&eframe::CreationContext::_new_kittest(ctx.clone()));
    let build=rustpic::build("fn main(){loop{}}",rustpic::TARGET,rustpic::CLOCK_HZ).unwrap();
    ide.suite.machine=Some(Machine::from_build(&build).unwrap());
    ide.suite.debug=true;
    let screen=egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(850.,560.));
    let mut render=|events| {
        let out=ctx.run(egui::RawInput{screen_rect:Some(screen),events,..Default::default()},|ctx|ide.suite_windows(ctx));
        out.shapes.into_iter().filter_map(|s|match s.shape{
            egui::Shape::Text(v) if s.clip_rect.contains(v.visual_bounding_rect().center())=>Some((v.galley.job.text.clone(),v.visual_bounding_rect().center())),
            _=>None
        }).collect::<HashMap<_,_>>()
    };
    let click=|p,pressed|vec![egui::Event::PointerMoved(p),egui::Event::PointerButton{pos:p,button:egui::PointerButton::Primary,pressed,modifiers:egui::Modifiers::NONE}];
    render(vec![]);
    let mut labels=render(vec![]);
    for label in ["RA0","RAM","3D PIC","Komut izi","Pinler"] {
        let p=labels[label];assert!(screen.contains(p));
        render(click(p,true));render(click(p,false));labels=render(vec![]);
        assert!(screen.contains(labels["RS Debugger / Simulator"]));
    }
    assert_eq!(ide.suite.machine.unwrap().memory(5)&1,1);
}
