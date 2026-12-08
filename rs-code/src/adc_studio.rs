//! Virtual ADC controls for the loaded native PIC simulator, never hardware I/O.
use eframe::egui;
use rustpic::simulator::Machine;
use crate::loc;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum State{Off,Idle,Busy,Stalled,Ready}
fn state(m:&Machine)->State{
    let ctrl=m.memory(0x1f);
    if ctrl&1==0{State::Off}
    else if ctrl&2!=0{if m.adc_conversion_pending(){State::Busy}else{State::Stalled}}
    else if m.memory(0x0c)&64!=0{State::Ready}
    else{State::Idle}
}
fn decoded(m:&Machine)->Option<u16>{
    // Raw SFRs can be written by the simulated firmware. This is an
    // interpretation of flags and bytes, not independent measurement evidence.
    if state(m)!=State::Ready{return None}
    let raw=u16::from_le_bytes([m.memory(0x9e),m.memory(0x1e)]);
    Some(if m.memory(0x9f)&128!=0{raw&1023}else{raw>>6})
}
pub fn show(ui:&mut egui::Ui,m:&mut Machine,tr:bool){
    let t=|en,tr_text|loc(tr,en,tr_text);
    ui.heading(t("ADC Studio — virtual inputs","ADC Stüdyosu — sanal girişler"));
    if m.device.id!="pic16f887"{
        ui.label(t("ADC model is available only for PIC16F887.","ADC modeli yalnız PIC16F887 için kullanılabilir."));return
    }
    ui.small(t("Explicit 10-bit codes, not measured voltages. Inputs apply to the next GO edge; reset and a new image clear all stimuli.",
        "Açık 10 bit kodlar, ölçülen gerilimler değil. Girişler bir sonraki GO kenarında alınır; reset ve yeni imaj tüm girişleri temizler."));
    egui::Grid::new("adc_stimuli").striped(true).show(ui,|ui|{
        ui.strong(t("Channel","Kanal"));ui.strong(t("Defined","Tanımlı"));ui.strong(t("Input code","Giriş kodu"));ui.end_row();
        for channel in 0..4u8{
            let old=m.analog_stimulus(channel).unwrap_or(None);
            let mut enabled=old.is_some();let mut code=old.unwrap_or(0);
            ui.monospace(format!("AN{channel} / RA{channel}"));
            let toggle=ui.checkbox(&mut enabled,"").on_hover_text(t("Undefined input stalls this limited model","Tanımsız giriş bu sınırlı modelde dönüşümü durdurur")).changed();
            let changed=ui.add_enabled(enabled,egui::Slider::new(&mut code,0..=1023)).changed();
            if toggle||changed{
                if let Err(e)=m.analog_input(channel,if enabled{Some(code)}else{None}){ui.label(e);}
            }
            ui.end_row();
        }
    });
    if ui.button(t("Clear all analog inputs","Tüm analog girişleri temizle")).clicked(){
        for channel in 0..4{let _=m.analog_input(channel,None);}
    }
    ui.separator();
    let ctrl=m.memory(0x1f);let cfg=m.memory(0x9f);
    let status=state(m);
    let status_label=match status{
        State::Off=>t("ADC disabled","ADC kapalı"),
        State::Idle=>t("Idle — no ready flag","Boşta — hazır flag yok"),
        State::Busy=>t("Conversion scheduled","Dönüşüm sürüyor"),
        State::Stalled=>t("GO set — no scheduled conversion","GO etkin — planlanmış dönüşüm yok"),
        State::Ready=>t("Result registers ready (ADIF)","Sonuç register'ları hazır (ADIF)"),
    };
    ui.strong(status_label);
    ui.label(format!("AN{}  ·  {}  ·  GO={}  ADIF={}",(ctrl>>2)&15,
        match ctrl>>6{1=>"Fosc/8",2=>"Fosc/32",_=>t("Unmodeled clock","Modellenmeyen saat")},
        (ctrl>>1)&1,(m.memory(0x0c)>>6)&1));
    ui.label(if cfg&128!=0{t("Right aligned","Sağa hizalı")}else{t("Left aligned","Sola hizalı")});
    if let Some(value)=decoded(m){
        ui.label(format!("{}: {value} / 1023",t("Decoded register value","Çözümlenen register değeri")));
        ui.add(egui::ProgressBar::new(value as f32/1023.).show_percentage());
    }else{ui.small(t("No current ready result. Raw bytes below may be stale.","Güncel hazır sonuç yok. Aşağıdaki ham baytlar eski olabilir."));}
    egui::Grid::new("adc_registers").striped(true).show(ui,|ui|{
        for (name,address) in [("ADCON0",0x1f),("ADCON1",0x9f),("ADRESH",0x1e),("ADRESL",0x9e),("PIR1",0x0c),("ANSEL",0x188),("TRISA",0x85)]{
            ui.monospace(name);ui.monospace(format!("0x{:02X}  {:08b}",m.memory(address),m.memory(address)));ui.end_row();
        }
    });
    ui.small(t("Instruction-boundary model only. No electrical circuit, acquisition, sensor disconnect or physical qualification.",
        "Yalnız komut sınırı modeli. Elektriksel devre, edinim, sensör bağlantı kopması veya fiziksel yeterlilik doğrulaması değildir."));
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn stimulus_and_ready_state_are_separate(){
        let source="fn main(){let ok:u8=hal_adc_sample(0,8,64);loop{}}";
        let b=rustpic::build(source,rustpic::TARGET,rustpic::CLOCK_HZ).unwrap();
        let mut m=Machine::from_build(&b).unwrap();
        assert_eq!(state(&m),State::Off);assert_eq!(decoded(&m),None);
        assert_eq!(m.analog_stimulus(0).unwrap(),None);
        m.analog_input(0,Some(0)).unwrap();assert_eq!(m.analog_stimulus(0).unwrap(),Some(0));
        m.run(500).unwrap();assert_eq!(state(&m),State::Ready);assert_eq!(decoded(&m),Some(0));
        m.analog_input(0,Some(1023)).unwrap();assert_eq!(decoded(&m),Some(0));
        m.reset();assert_eq!(m.analog_stimulus(0).unwrap(),None);assert_eq!(decoded(&m),None);
    }
    #[test]
    fn missing_stimulus_does_not_display_old_result(){
        let b=rustpic::build("fn main(){let ok:u8=hal_adc_sample(1,32,16);loop{}}",rustpic::TARGET,rustpic::CLOCK_HZ).unwrap();
        let mut m=Machine::from_build(&b).unwrap();
        let mut stalled=false;
        for _ in 0..300{
            m.step().unwrap();
            if state(&m)==State::Stalled{stalled=true;assert_eq!(decoded(&m),None);}
        }
        assert!(stalled);assert_eq!(state(&m),State::Off);assert_eq!(decoded(&m),None);
    }
}
