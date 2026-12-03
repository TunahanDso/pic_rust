//! Proteus interoperability through explicit user-supplied open netlists and references.
use std::{collections::BTreeMap,fs,io::Read,path::{Path,PathBuf}};
use eframe::egui::{self,Color32};
use crate::{hardware,project::Project};
#[derive(Default)]
pub struct View{pub open:bool,project:Option<PathBuf>,netlist:Option<PathBuf>,native:Option<PathBuf>,nets:BTreeMap<String,String>,reference:String,query:String,status:String,automation:crate::proteus_automation::View,trace:crate::external_trace::View}
pub fn read_netlist(path:&Path)->Result<BTreeMap<String,String>,String>{
 let mut raw=Vec::new();fs::File::open(path).map_err(|e|e.to_string())?.take(2_000_001).read_to_end(&mut raw).map_err(|e|e.to_string())?;
 if raw.len()>2_000_000{return Err("Netlist exceeds 2 MB".into());}
 crate::package_view::parse(std::str::from_utf8(&raw).map_err(|e|e.to_string())?)
}
pub fn lookup<'a>(nets:&'a BTreeMap<String,String>,reference:&str,pin:u8)->Option<&'a str>{
 let prefix=format!("{}.",reference.trim().to_ascii_uppercase());
 let numeric=format!("{prefix}{pin}");
 let signal=hardware::PINS.get(pin.checked_sub(1)? as usize)?;
 let labels:Vec<_>=signal.split('/').collect();
 let named=nets.iter().filter(|(key,_)|key.strip_prefix(&prefix).is_some_and(|s|s.split('/').any(|part|labels.contains(&part)))).map(|(_,n)|n.as_str());
 let mut candidates=nets.get(&numeric).map(String::as_str).into_iter().chain(named);
 let first=candidates.next()?;if candidates.any(|n|n!=first){None}else{Some(first)}
}
fn report(board:&hardware::Board,nets:&BTreeMap<String,String>,reference:&str)->String{
 let mut text=String::from("pin,signal,expected_net,imported_net,status\n");
 let quote=|s:&str|format!("\"{}\"",s.replace('"',"\"\""));
 for (&pin,expected) in &board.pins{if expected.is_empty(){continue;}let found=lookup(nets,reference,pin);let status=match found{Some(n)if n.eq_ignore_ascii_case(expected)=>"label_match",Some(_)=>"label_differs",None=>"missing_or_ambiguous"};
 text.push_str(&format!("{pin},{},{},{},{status}\n",quote(hardware::PINS.get(pin.saturating_sub(1)as usize).copied().unwrap_or("?")),quote(expected),quote(found.unwrap_or(""))));}
 text
}
impl View{
 pub fn show(&mut self,ctx:&egui::Context,project:Option<&Project>,hex:Option<&Path>,tr:bool)->Option<(BTreeMap<String,String>,String)>{
 self.automation.poll(ctx);
 if !self.open{return None;}
 let current=project.map(|p|p.path.clone());if current!=self.project{if self.automation.busy(){return None;}*self=Self{open:true,project:current,reference:"U1".into(),..Default::default()};if let Some(p)=project{match crate::proteus_link::load(p){Ok(Some(link))=>{self.native=link.native;self.netlist=link.netlist;self.reference=link.reference;if let Some(n)=&self.netlist{match read_netlist(n){Ok(nets)=>self.nets=nets,Err(e)=>self.status=e}}},Ok(None)=>{},Err(e)=>self.status=e}}}
 if self.reference.is_empty(){self.reference="U1".into();}
 let t=|en,translation|crate::loc(tr,en,translation);
 let mut open=self.open;let mut apply=false;
 egui::Window::new(t("Proteus Bridge","Proteus Köprüsü")).open(&mut open).default_width(740.).max_height((ctx.screen_rect().height()-80.).max(200.)).vscroll(true).show(ctx,|ui|{
  ui.heading(t("Project, netlist and firmware handoff","Proje, netlist ve firmware aktarımı"));
  ui.small(t("Native project files are not parsed; Windows automation is experimental.","Yerel proje dosyaları ayrıştırılmaz; Windows otomasyonu deneysel."));
  ui.group(|ui|{
   ui.strong(t("1. Firmware handoff","1. Firmware aktarımı"));
   if let Some(p)=hex.filter(|p|p.is_file()){ui.colored_label(Color32::LIGHT_GREEN,t("Current exported HEX available","Güncel dışa aktarılmış HEX mevcut"));ui.monospace(p.display().to_string());if ui.button(t("Copy HEX path","HEX yolunu kopyala")).clicked(){ctx.copy_text(p.display().to_string());}}
   else{ui.colored_label(Color32::YELLOW,t("Build F5 and export first","Önce F5 ile derle ve dışa aktar"));}
   if let Some(p)=project{ui.label(format!("{} · {} Hz",p.manifest.target.to_uppercase(),p.manifest.clock_hz));}
   ui.small(t("Set the copied HEX as Program File in Proteus and match the clock manually.","Kopyalanan HEX'i Proteus Program File alanına seç, saat frekansını elle eşleştir."));
  });
  ui.group(|ui|{
   ui.strong(t("2. External circuit","2. Harici devre"));
   if ui.add_enabled(!self.automation.busy(),egui::Button::new(t("Select .pdsprj / .dsn reference"," .pdsprj / .dsn referansı seç"))).clicked(){if let Some(p)=rfd::FileDialog::new().add_filter("Proteus", &["pdsprj","dsn"]).pick_file(){self.native=Some(p);self.automation.invalidate_selection();}}
   if let Some(p)=&self.native{ui.monospace(p.display().to_string());if ui.button(t("Copy project path","Proje yolunu kopyala")).clicked(){ctx.copy_text(p.display().to_string());}}
   if ui.button(t("Import exported SDF / PADS ASCII","Dışa aktarılmış SDF / PADS ASCII içe aktar")).clicked(){if let Some(p)=rfd::FileDialog::new().add_filter("Netlist",&["sdf","net","asc","txt"]).pick_file(){match read_netlist(&p){Ok(n)=>{self.nets=n;self.netlist=Some(p);self.status=t("Netlist loaded","Netlist yüklendi").into();},Err(e)=>self.status=e}}}
   if let Some(p)=&self.netlist{ui.small(p.display().to_string());}
   ui.horizontal(|ui|{ui.label(t("PIC component reference","PIC bileşen referansı"));ui.add(egui::TextEdit::singleline(&mut self.reference).desired_width(100.));});
   ui.label(format!("{}: {}",t("Imported endpoints","İçe aktarılan bağlantı uçları"),self.nets.len()));
   if let Some(p)=project{if ui.button(t("Save project link","Proje bağlantısını kaydet")).clicked(){let l=crate::proteus_link::Link{schema_version:1,native:self.native.clone(),netlist:self.netlist.clone(),reference:self.reference.clone()};self.status=match crate::proteus_link::save(p,&l){Ok(())=>t("Saved proteus/link.json (local paths, no automatic launch)","proteus/link.json kaydedildi (yerel yollar, otomatik açma yok)").into(),Err(e)=>e};}}
   ui.small(t("Saved links reopen as references only; executable and automation approval are never persisted.","Kaydedilen bağlantılar yalnız referans olarak açılır; çalıştırılabilir dosya ve otomasyon onayı saklanmaz."));
   if ui.add_enabled(!self.nets.is_empty(),egui::Button::new(t("Send net mapping to 3D simulator","Net eşlemesini 3D simülatöre aktar"))).clicked(){apply=true;}
  });
  ui.group(|ui|{
   ui.strong(t("3. Design comparison","3. Tasarım karşılaştırması"));
   if let Some(p)=project{match hardware::load(p){
    Ok(Some(b))=>{
      let findings=b.findings(&p.manifest.target);let errors=findings.iter().filter(|x|x.error).count();ui.label(format!("ERC: {} {} / {} {}",errors,t("errors","hata"),findings.len()-errors,t("warnings","uyarı")));
      for f in findings{ui.colored_label(if f.error{Color32::LIGHT_RED}else{Color32::YELLOW},format!("{} · {}",f.code,f.detail));}
      egui::Grid::new("proteus_pin_compare").striped(true).show(ui,|ui|{
       for title in [t("Pin","Pin"),t("Design net","Tasarım hattı"),t("Imported net","İçe aktarılan"),t("Label check","Etiket kontrolü")]{ui.strong(title);}ui.end_row();
       for (&pin,n) in &b.pins{if n.is_empty(){continue;}ui.monospace(format!("{pin} {}",hardware::PINS[pin as usize-1]));ui.label(n);let found=lookup(&self.nets,&self.reference,pin);ui.label(found.unwrap_or("—"));let same=found.is_some_and(|v|v.eq_ignore_ascii_case(n));ui.colored_label(if same{Color32::LIGHT_GREEN}else{Color32::YELLOW},if same{t("Match","Eşleşiyor")}else if found.is_some(){t("Different label","Farklı etiket")}else{t("Missing / ambiguous","Eksik / belirsiz")});ui.end_row();}
      });
      if ui.button(t("Export mapping CSV","Eşleme CSV dışa aktar")).clicked(){if let Some(path)=rfd::FileDialog::new().set_file_name("proteus-mapping.csv").save_file(){self.status=match fs::write(path,report(&b,&self.nets,&self.reference)){Ok(())=>t("Mapping exported","Eşleme dışa aktarıldı").into(),Err(e)=>e.to_string()};}}
    },Ok(None)=>{ui.small(t("Save an RS hardware design to compare expected nets.","Beklenen hatları karşılaştırmak için RS donanım şemasını kaydet."));},Err(e)=>{ui.colored_label(Color32::LIGHT_RED,e);}
   }}
   ui.small(t("Matching labels are not electrical equivalence or physical validation. Different names can describe the same net.","Eşleşen etiketler elektriksel eşdeğerlik veya fiziksel doğrulama değildir. Farklı adlar aynı hattı tanımlayabilir."));
  });
  self.automation.show(ui,self.native.as_deref(),hex,project.map(|p|p.manifest.clock_hz),tr);
  ui.collapsing(t("Measurement studio (offline)","Ölçüm stüdyosu (çevrimdışı)"),|ui|{self.trace.show(ui,tr);});
  ui.collapsing(t("Imported connectivity","İçe aktarılan bağlantılar"),|ui|{ui.text_edit_singleline(&mut self.query);let q=self.query.to_lowercase();egui::ScrollArea::vertical().id_salt("proteus_nets").max_height(220.).show(ui,|ui|{for (k,v) in self.nets.iter().filter(|(k,v)|k.to_lowercase().contains(&q)||v.to_lowercase().contains(&q)).take(500){ui.monospace(format!("{k} → {v}"));}});});
  ui.small(&self.status);
 });self.open=open;if apply{Some((self.nets.clone(),self.reference.clone()))}else{None}
 }
}
#[cfg(test)]mod tests{use super::*;#[test]fn numeric_named_and_conflicting(){let mut nets=BTreeMap::from([("U1.19".into(),"LED".into()),("U1.RC3/SCL".into(),"SCL".into())]);assert_eq!(lookup(&nets,"u1",19),Some("LED"));assert_eq!(lookup(&nets,"U1",18),Some("SCL"));nets.insert("U1.RD0".into(),"OTHER".into());assert_eq!(lookup(&nets,"U1",19),None);assert_eq!(lookup(&nets,"U1",0),None);}}
