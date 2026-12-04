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
        assert!(screen.contains(labels["RS Simülasyon Stüdyosu"]));
    }
    assert_eq!(ide.suite.machine.unwrap().memory(5)&1,1);
}

#[test]
fn firmware_only_project_build_preserves_invalid_schematic_and_allows_both_power_choices(){
    let dir=tempfile::tempdir().unwrap();
    let p=Project::create(dir.path(),"firmware_mode_test","fn main(){loop{}}").unwrap();
    let mut b=hardware::Board::new(hardware::Profile::Custom);
    b.decoupling=false;
    hardware::save(&p,&b).unwrap();
    let ctx=egui::Context::default();
    let mut ide=Ide::new(&eframe::CreationContext::_new_kittest(ctx));
    ide.attach_project(p.clone()).unwrap();
    assert!(ide.build(true).is_err());
    ide.hardware.attach(&p);
    ide.hardware.board.as_mut().unwrap().notes.push_str(" unsaved draft");
    ide.hardware.open=false;
    ide.suite.program_tool_power=true;
    ide.suite.program_low_load=true;
    ide.set_firmware_only(true);
    assert!(ide.suite.program_tool_power);
    assert!(!ide.suite.program_low_load);
    assert!(ide.hardware.dirty());
    ide.build(true).unwrap();
    assert!(ide.firmware_only_ready());
    assert_eq!(hardware::load(&p).unwrap(),Some(b));
    ide.suite.program_tool_power=false;
    assert!(ide.firmware_only_ready());
    ide.suite.program_tool_power=true;
    assert!(ide.firmware_only_ready());
    let req=programmer::Request{exe:PathBuf::new(),tool:"PK3".into(),target:"pic16f887".into(),mode:programmer::Mode::Program,hex:None,voltage:String::new(),tool_power:true,setpoint:"4.75".into(),low_load:false,wiring:true,confirmed:true,release:false,experimental_id:false};
    assert!(programmer::electrical_check(&req).is_err());
    let req=programmer::Request{low_load:true,..req};
    assert!(programmer::electrical_check(&req).is_ok());
    ide.set_firmware_only(false);
    assert!(ide.artifact.is_none());
    assert!(ide.build(true).is_err());
}
