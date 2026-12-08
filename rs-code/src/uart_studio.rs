//! Virtual UART terminal. No operating-system serial port, files or hardware I/O.
use eframe::egui;
use rustpic::simulator::Machine;
use crate::loc;
use std::fmt::Write;

#[derive(Default)]
pub struct View{
    draft:String,ascii:bool,framing_error:bool,message:Option<Result<u64,String>>,
}
fn parse_byte(input:&str,ascii:bool)->Result<u8,&'static str>{
    if ascii{
        let b=input.as_bytes();
        if b.len()==1&&b[0].is_ascii()&&!b[0].is_ascii_control(){return Ok(b[0]);}
        return Err("Enter exactly one printable ASCII byte");
    }
    let s=input.trim();
    let s=s.strip_prefix("0x").or_else(||s.strip_prefix("0X")).unwrap_or(s);
    if s.is_empty()||s.len()>2||!s.bytes().all(|b|b.is_ascii_hexdigit()){return Err("Enter one hex byte (00..FF)");}
    u8::from_str_radix(s,16).map_err(|_|"Enter one hex byte (00..FF)")
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum RxState{Unsupported,Halted,Off,Overrun,Pending,Ready}
fn rx_state(m:&Machine)->RxState{
    if m.device.id!="pic16f887"{RxState::Unsupported}
    else if m.halted.is_some(){RxState::Halted}
    else if m.uart_rx_bit_cycles().is_none(){RxState::Off}
    else if m.memory(0x18)&2!=0{RxState::Overrun}
    else if m.uart_rx_pending(){RxState::Pending}
    else{RxState::Ready}
}
fn schedule(m:&mut Machine,byte:u8,ferr:bool)->Result<u64,String>{
    // FIFO full alone is intentionally not blocked: students can demonstrate
    // a third completed frame causing OERR. Busy/disabled/overrun is blocked.
    if rx_state(m)!=RxState::Ready{return Err("Virtual receiver is not ready".into());}
    let cycle=m.cycles;m.uart_receive(byte,ferr)?;Ok(cycle)
}
fn escaped(bytes:impl Iterator<Item=u8>)->String{
    let mut out=String::new();
    for b in bytes{
        match b{
            b'\\'=>out.push_str("\\\\"),
            32..=126=>out.push(b as char),
            _=>{let _=write!(&mut out,"\\x{b:02X}");}
        }
    }
    out
}
fn hex(bytes:impl Iterator<Item=u8>)->String{
    let mut out=String::new();
    for b in bytes{if !out.is_empty(){out.push(' ');}let _=write!(&mut out,"{b:02X}");}
    out
}
impl View{
    pub fn show(&mut self,ui:&mut egui::Ui,m:&mut Machine,tr:bool){
        let t=|en,tr_text|loc(tr,en,tr_text);
        ui.heading(t("UART Terminal Studio — virtual","UART Terminal Stüdyosu — sanal"));
        if m.device.id!="pic16f887"{ui.label(t("Only PIC16F887 is modeled.","Yalnız PIC16F887 modelleniyor."));return}
        ui.small(t("No physical serial connection. Firmware controls configuration and recovery. Run or step to advance virtual time.",
            "Fiziksel seri bağlantı yok. Ayar ve kurtarma firmware'e aittir. Sanal zamanı ilerletmek için çalıştır veya adımla."));
        let tx=m.uart_bit_cycles();let rx=m.uart_rx_bit_cycles();
        for (name,cycles) in [("TX",tx),("RX",rx)]{
            ui.label(match cycles{Some(c)=>format!("{name}: {:.2} baud · {c} µs/bit · 8N1",1_000_000./f64::from(c)),
                None=>format!("{name}: {}",t("disabled / unmodeled","kapalı / modellenmiyor"))});
        }
        ui.monospace(format!("TXIF={}  TRMT={}  RCIF={}  FERR={}  OERR={}",
            (m.memory(0x0c)>>4)&1,(m.memory(0x98)>>1)&1,(m.memory(0x0c)>>5)&1,(m.memory(0x18)>>2)&1,(m.memory(0x18)>>1)&1));
        ui.label(format!("{}: {}",t("Virtual TX line","Sanal TX hattı"),match m.uart_tx_level(){Some(true)=>"HIGH",Some(false)=>"LOW",None=>"—"}));
        ui.separator();
        ui.strong(t("Inject one virtual RX frame","Bir sanal RX çerçevesi gönder"));
        ui.horizontal_wrapped(|ui|{
            ui.radio_value(&mut self.ascii,false,"HEX");
            ui.radio_value(&mut self.ascii,true,"ASCII");
            ui.add(egui::TextEdit::singleline(&mut self.draft).char_limit(4).desired_width(100.).hint_text(if self.ascii{"A"}else{"41"}));
            ui.checkbox(&mut self.framing_error,t("Inject FERR","FERR oluştur"));
        });
        let status=rx_state(m);
        ui.label(match status{
            RxState::Unsupported=>t("Unsupported target","Desteklenmeyen hedef"),
            RxState::Halted=>t("CPU halted; reset required","CPU durmuş; reset gerekli"),
            RxState::Off=>t("RX disabled or unsupported mode","RX kapalı veya desteklenmeyen mod"),
            RxState::Overrun=>t("OERR: firmware recovery required","OERR: firmware kurtarması gerekli"),
            RxState::Pending=>t("Frame in progress; advance CPU","Çerçeve sürüyor; CPU'yu ilerlet"),
            RxState::Ready=>t("Ready to schedule one frame","Bir çerçeve zamanlanabilir"),
        });
        let parsed=parse_byte(&self.draft,self.ascii);
        if let Err(e)=&parsed{if !self.draft.is_empty(){ui.small(*e);}}
        if ui.add_enabled(status==RxState::Ready&&parsed.is_ok(),egui::Button::new(t("Schedule RX frame","RX çerçevesi zamanla"))).clicked(){
            if let Ok(b)=parsed{self.message=Some(schedule(m,b,self.framing_error));}
        }
        if let Some(msg)=&self.message{match msg{
            Ok(c)=>{ui.small(format!("{}: {c}",t("Last scheduled at cycle (not delivery confirmation)","Son zamanlama çevrimi (teslim onayı değil)")));},
            Err(e)=>{ui.small(e);},
        }}
        ui.label(format!("FIFO: {} / 2",m.uart_rx_len()));
        if m.uart_rx_len()==2{ui.small(t("Next completed frame may cause overrun.","Sonraki tamamlanan çerçeve taşmaya neden olabilir."));}
        if let Some(head)=m.uart_rx_peek(){ui.monospace(format!("{}: 0x{:02X}  FERR={}",t("Head (non-consuming)","İlk bayt (tüketmez)"),head.byte,u8::from(head.framing_error)));}
        let d=m.uart_rx_diagnostics();
        ui.small(format!("{}: {}  ·  {}: {}  ·  {}: {}  ·  {}: {}  ·  {}: {}",
            t("Accepted","Alınan"),d.accepted,t("Overrun lost","Taşmada kayıp"),d.overrun_lost,t("Rejected","Reddedilen"),d.rejected,t("Aborted","İptal"),d.aborted,t("Empty reads","Boş okumalar"),d.empty_reads));
        ui.separator();
        let history=m.uart_tx_events();
        let (rejected,aborted,dropped)=m.uart_tx_diagnostics();
        ui.strong(format!("{}: {} / 1024",t("Completed TX frames","Tamamlanan TX çerçeveleri"),history.len()));
        ui.small(format!("{}: {rejected}  ·  {}: {aborted}  ·  {}: {dropped}",
            t("Rejected writes","Reddedilen yazımlar"),t("Aborted bytes","İptal edilen baytlar"),t("History evictions","Geçmişten düşenler")));
        let text=escaped(history.iter().map(|f|f.byte));
        let bytes=hex(history.iter().map(|f|f.byte));
        ui.horizontal_wrapped(|ui|{
            if ui.add_enabled(!history.is_empty(),egui::Button::new(t("Copy escaped ASCII","ASCII gösterimini kopyala"))).clicked(){ui.ctx().copy_text(text.clone());}
            if ui.add_enabled(!history.is_empty(),egui::Button::new(t("Copy HEX","HEX kopyala"))).clicked(){ui.ctx().copy_text(bytes);}
        });
        // Display the last 128 bytes, copying the entire retained history.
        let tail=escaped(history.iter().skip(history.len().saturating_sub(128)).map(|f|f.byte));
        ui.monospace(if tail.is_empty(){"—".into()}else{tail});
        ui.small(t("Last 128 bytes shown; copy includes retained history. Nonprintables escaped.","Son 128 bayt görünür; kopyalama tüm tutulan geçmişi içerir. Yazdırılamayan baytlar kaçışlıdır."));
        egui::Grid::new("uart_completed_frames").striped(true).show(ui,|ui|{
            for h in ["HEX",t("ASCII","ASCII"),t("Start cycle","Başlangıç"),t("End cycle","Bitiş"),t("Bit cycles","Bit çevrimi")]{ui.strong(h);}
            ui.end_row();
            for f in history.iter().rev().take(64){
                ui.monospace(format!("{:02X}",f.byte));ui.monospace(escaped(std::iter::once(f.byte)));
                ui.monospace(f.start_cycle.to_string());ui.monospace(f.end_cycle.to_string());ui.monospace(f.bit_cycles.to_string());ui.end_row();
            }
        });
        ui.small(t("Latest 64 frame rows, newest first. Reset/new build clears terminal session and simulator history.",
            "Son 64 çerçeve, en yeni önce. Reset/yeni derleme terminal oturumunu ve simülatör geçmişini temizler."));
        ui.collapsing(t("Raw UART registers (non-consuming)","Ham UART yazmaçları (tüketmez)"),|ui|{
            egui::Grid::new("uart_sfr").show(ui,|ui|{
                for (name,a) in [("TXSTA",0x98),("RCSTA",0x18),("PIR1",0x0c),("TXREG",0x19),("RCREG",0x1a),("BAUDCTL",0x187),("SPBRG",0x99),("SPBRGH",0x9a)]{
                    ui.monospace(name);ui.monospace(format!("0x{:02X}  {:08b}",m.memory(a),m.memory(a)));ui.end_row();
                }
            });
        });
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    fn echo()->Machine{
        let b=rustpic::build(include_str!("../../examples/hal_uart_echo/main.rs"),rustpic::TARGET,rustpic::CLOCK_HZ).unwrap();
        Machine::from_build(&b).unwrap()
    }
    #[test]fn parser_and_binary_safe_rendering(){
        for (s,b) in [("0",0),("00",0),("0x41",65),("fF",255),(" 7 ",7)]{assert_eq!(parse_byte(s,false),Ok(b));}
        for s in ["","0x","100","-1","0g","41 42","ＦＦ"]{assert!(parse_byte(s,false).is_err());}
        assert_eq!(parse_byte(" ",true),Ok(32));assert_eq!(parse_byte("A",true),Ok(65));
        for s in ["","AB","é","\n"]{assert!(parse_byte(s,true).is_err());}
        assert_eq!(escaped([0,65,92,10,255].into_iter()),"\\x00A\\\\\\x0A\\xFF");
        assert_eq!(hex([0,65,255].into_iter()),"00 41 FF");
    }
    #[test]fn schedule_echo_without_consuming_or_fabricating_data(){
        let mut m=echo();assert_eq!(rx_state(&m),RxState::Off);
        assert!(schedule(&mut m,65,false).is_err());
        m.run(300).unwrap();assert_eq!(rx_state(&m),RxState::Ready);
        assert_eq!(schedule(&mut m,0,false),Ok(m.cycles));
        assert_eq!(rx_state(&m),RxState::Pending);
        assert!(schedule(&mut m,65,false).is_err());
        assert!(m.uart_tx_events().is_empty());
        m.run(4000).unwrap();
        assert_eq!(hex(m.uart_tx_events().iter().map(|f|f.byte)),"00");
        schedule(&mut m,65,true).unwrap();m.run(4000).unwrap();
        assert_eq!(m.uart_tx_events().len(),1);
        assert_eq!(m.latch(8),64);
        m.reset();assert_eq!(rx_state(&m),RxState::Off);assert!(m.uart_tx_events().is_empty());
    }
    #[test]fn fifo_full_is_deliberate_overrun_experiment(){
        let b=rustpic::build("fn main(){hal_uart_configure(9600);let e:u8=hal_uart_rx_enable();loop{}}",rustpic::TARGET,rustpic::CLOCK_HZ).unwrap();
        let mut m=Machine::from_build(&b).unwrap();m.run(300).unwrap();
        for byte in [1,2,3]{schedule(&mut m,byte,byte==2).unwrap();m.run(1200).unwrap();}
        assert_eq!(rx_state(&m),RxState::Overrun);assert_eq!(m.uart_rx_len(),2);
        assert_eq!(m.uart_rx_peek().unwrap().byte,1);
        assert_eq!(m.memory(0x1a),1);assert_eq!(m.uart_rx_len(),2);
        assert!(schedule(&mut m,4,false).is_err());
    }
}
