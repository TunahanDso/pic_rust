//! File-based external measurement analysis. Never labels imported data as a live signal.
use eframe::egui::{self,Color32,Stroke};
use std::{io::Read,path::{Path,PathBuf}};
const LIMIT:u64=8*1024*1024;
const MAX_ROWS:usize=100_000;
const MAX_CHANNELS:usize=16;
#[derive(Debug)]
struct Trace{names:Vec<String>,time:Vec<f64>,values:Vec<Vec<f64>>}
fn fields(line:&str,sep:char)->Result<Vec<String>,String>{
 let mut out=Vec::new();let mut field=String::new();let mut quoted=false;let mut closed=false;let mut it=line.chars().peekable();
 while let Some(c)=it.next(){
  if quoted{if c=='"'{if it.peek()==Some(&'"'){it.next();field.push('"');}else{quoted=false;closed=true;}}else{field.push(c);}continue;}
  if c==sep{out.push(std::mem::take(&mut field).trim().to_owned());closed=false;continue;}
  if closed{if !c.is_whitespace(){return Err("Unexpected content after quoted field".into());}continue;}
  if c=='"'{if !field.trim().is_empty(){return Err("Unexpected quote".into());}field.clear();quoted=true;}else{field.push(c);}
 }
 if quoted{return Err("Unclosed CSV quote".into());}out.push(field.trim().to_owned());Ok(out)
}
fn parse(raw:&str,sep:char,scale:f64,decimal_comma:bool)->Result<Trace,String>{
 if !matches!(sep,','|';'|'\t')||!scale.is_finite()||scale<=0.||decimal_comma&&sep==','{return Err("Invalid import settings".into());}
 let mut lines=raw.trim_start_matches('\u{feff}').lines().enumerate().filter(|(_,l)|!l.trim().is_empty());
 let (_,header)=lines.next().ok_or("Missing header")?;let names=fields(header,sep)?;
 if names.len()<2||names.len()>MAX_CHANNELS+1||names.iter().any(|n|n.is_empty()||n.len()>128||n.chars().any(char::is_control)){return Err("Expected time column and 1–16 named signal columns".into());}
 let unique:std::collections::BTreeSet<_>=names.iter().collect();if unique.len()!=names.len(){return Err("Duplicate column names".into());}
 let mut t=Trace{names:names[1..].to_vec(),time:Vec::new(),values:vec![Vec::new();names.len()-1]};
 let num=|s:&str|->Result<f64,String>{let v=if decimal_comma{s.replace(',',".")}else{s.to_owned()};let v=v.parse::<f64>().map_err(|_|format!("Not a numeric value: {s}"))?;if !v.is_finite()||v.abs()>1e100{return Err("Nonfinite or excessive value".into());}Ok(v)};
 for (line_no,line) in lines{if t.time.len()>=MAX_ROWS{return Err("Trace exceeds 100000 rows".into());}let row=fields(line,sep)?;if row.len()!=names.len(){return Err(format!("Column count mismatch at line {}",line_no+1));}let time=num(&row[0])?*scale;
  if !time.is_finite()||time.abs()>1e12||t.time.last().is_some_and(|p|time<*p){return Err(format!("Invalid or decreasing time at line {}",line_no+1));}
  t.time.push(time);for (i,s) in row[1..].iter().enumerate(){t.values[i].push(num(s)?);}
 }
 if t.time.len()<2||t.time.last()==t.time.first(){return Err("At least two distinct timestamps required".into());}Ok(t)
}
fn load(path:&Path,sep:char,scale:f64,decimal_comma:bool)->Result<Trace,String>{
 let mut bytes=Vec::new();std::fs::File::open(path).map_err(|e|e.to_string())?.take(LIMIT+1).read_to_end(&mut bytes).map_err(|e|e.to_string())?;
 if bytes.len() as u64>LIMIT{return Err("Measurement file exceeds 8 MiB".into());}
 parse(std::str::from_utf8(&bytes).map_err(|_|"Expected UTF-8 text export")?,sep,scale,decimal_comma)
}
#[derive(Debug,PartialEq)]
struct Stats{min:f64,max:f64,mean:f64,rms:f64}
fn stats(xs:&[f64])->Option<Stats>{if xs.is_empty(){return None;}let (mut min,mut max,mut sum,mut square)=(f64::INFINITY,f64::NEG_INFINITY,0.,0.);for &x in xs{min=min.min(x);max=max.max(x);sum+=x;square+=x*x;}Some(Stats{min,max,mean:sum/xs.len() as f64,rms:(square/xs.len() as f64).sqrt()})}
pub struct View{path:Option<PathBuf>,data:Option<Trace>,delimiter:usize,unit:usize,decimal_comma:bool,channel:usize,start:f64,end:f64,cursor_a:f64,cursor_b:f64,status:String}
impl Default for View{fn default()->Self{Self{path:None,data:None,delimiter:0,unit:0,decimal_comma:false,channel:0,start:0.,end:1.,cursor_a:0.25,cursor_b:0.75,status:String::new()}}}
impl View{
 pub fn show(&mut self,ui:&mut egui::Ui,tr:bool){
 let t=|en,translation|crate::loc(tr,en,translation);
 ui.group(|ui|{
 ui.heading(t("External simulation measurements","Harici simülasyon ölçümleri"));
 ui.small(t("Offline import: export time-domain graph data in Proteus; use UTF-8 numeric text, first column time, remaining columns signals. No live connection.","Çevrimdışı içe aktarma: Proteus'ta zaman grafiği verisini dışa aktar; UTF-8 sayısal metin, ilk sütun zaman, kalanlar sinyaller. Canlı bağlantı değildir."));
 ui.horizontal_wrapped(|ui|{for (i,n) in [t("Comma","Virgül"),t("Semicolon","Noktalı virgül"),"TAB"].iter().enumerate(){ui.selectable_value(&mut self.delimiter,i,*n);}ui.separator();ui.label(t("Time unit in file","Dosyadaki zaman birimi"));for(i,n)in ["s","ms","µs","ns"].iter().enumerate(){ui.selectable_value(&mut self.unit,i,*n);}});
 ui.add_enabled(self.delimiter!=0,egui::Checkbox::new(&mut self.decimal_comma,t("Decimal comma","Ondalık virgül")));
 if ui.button(t("Choose exported CSV / text","Dışa aktarılan CSV / metni seç")).clicked(){if let Some(path)=rfd::FileDialog::new().add_filter("Measurement data",&["csv","txt","tsv"]).pick_file(){self.path=Some(path);self.data=None;self.status.clear();}}
 if let Some(path)=&self.path{ui.small(path.display().to_string());if ui.button(t("Import / reload with these settings","Bu ayarlarla içe aktar / yenile")).clicked(){
 self.data=None;match load(path,[',',';','\t'][self.delimiter],[1.,1e-3,1e-6,1e-9][self.unit],self.decimal_comma&&self.delimiter!=0){Ok(d)=>{self.data=Some(d);self.channel=0;self.start=0.;self.end=1.;self.status=t("Measurement file imported","Ölçüm dosyası içe aktarıldı").into();},Err(e)=>self.status=e}
 }}
 ui.small(&self.status);
 let Some(d)=&self.data else{return;};
 ui.label(format!("{}: {} | {}: {} | Δt: {:.9} s",t("Samples","Örnek"),d.time.len(),t("Signals","Sinyal"),d.names.len(),d.time.last().unwrap()-d.time[0]));
 egui::ComboBox::from_id_salt("external_trace_channel").selected_text(&d.names[self.channel]).show_ui(ui,|ui|{for(i,n)in d.names.iter().enumerate(){ui.selectable_value(&mut self.channel,i,n);}});
 ui.add(egui::Slider::new(&mut self.start,0.0..=0.999).text(t("Window start (fraction)","Pencere başlangıcı (oran)")));
 ui.add(egui::Slider::new(&mut self.end,0.001..=1.0).text(t("Window end (fraction)","Pencere sonu (oran)")));
 if self.end<=self.start{self.end=(self.start+0.001).min(1.);}
 let base=d.time[0];let total=d.time.last().unwrap()-base;let lo=base+self.start*total;let hi=base+self.end*total;
 let a=d.time.partition_point(|x|*x<lo);let b=d.time.partition_point(|x|*x<=hi);
 let ys=&d.values[self.channel][a..b];
 let Some(s)=stats(ys)else{ui.label(t("No samples in this window","Bu pencerede örnek yok"));return;};
 ui.horizontal_wrapped(|ui|{for(n,v)in [(t("Min","Min"),s.min),(t("Max","Maks"),s.max),("Vpp / Δ",s.max-s.min),(t("Mean","Ortalama"),s.mean),("RMS",s.rms)]{ui.group(|ui|{ui.small(n);ui.strong(format!("{v:.6}"));});}});
 ui.small(t("Mean and RMS are sample-weighted, not time-weighted. Values use the source column's units.","Ortalama ve RMS örnek ağırlıklıdır, zaman ağırlıklı değildir. Değerler kaynak sütununun birimindedir."));
 let(rect,_)=ui.allocate_exact_size(egui::vec2(ui.available_width().max(200.),220.),egui::Sense::hover());let painter=ui.painter_at(rect);painter.rect_filled(rect,4.,ui.visuals().extreme_bg_color);
 let plot=rect.shrink2(egui::vec2(40.,20.));let range=(s.max-s.min).max(1e-12);let y=|v:f64|plot.bottom()-((v-s.min)/range)as f32*plot.height();
 let x=|v:f64|plot.left()+((v-lo)/(hi-lo).max(1e-30))as f32*plot.width();
 for i in 0..=4{let f=i as f32/4.;let yy=plot.bottom()-f*plot.height();painter.line_segment([egui::pos2(plot.left(),yy),egui::pos2(plot.right(),yy)],Stroke::new(1_f32,ui.visuals().widgets.noninteractive.bg_stroke.color));painter.text(egui::pos2(plot.left()-3.,yy),egui::Align2::RIGHT_CENTER,format!("{:.3}",s.min+range*f as f64),egui::FontId::monospace(9.),ui.visuals().text_color());}
 // Min/max envelope per display pixel preserves spikes while bounding draw calls.
 let bins=(plot.width().max(1.) as usize).min(1200);let mut envelope=vec![None::<(f64,f64)>;bins];
 for i in a..b{let j=(((d.time[i]-lo)/(hi-lo).max(1e-30))*bins as f64).clamp(0.,(bins-1)as f64)as usize;let v=d.values[self.channel][i];envelope[j]=Some(match envelope[j]{Some((mn,mx))=>(mn.min(v),mx.max(v)),None=>(v,v)});}
 let color=Color32::from_rgb(62,184,167);let mut prev=None;
 for(j,bin)in envelope.into_iter().enumerate(){if let Some((mn,mx))=bin{let xx=plot.left()+(j as f32+0.5)*plot.width()/bins as f32;let mid=egui::pos2(xx,y((mn+mx)/2.));painter.line_segment([egui::pos2(xx,y(mn)),egui::pos2(xx,y(mx))],Stroke::new(1.5_f32,color));if let Some(p)=prev{painter.line_segment([p,mid],Stroke::new(1_f32,color));}prev=Some(mid);}}
 for (f,c) in [(self.cursor_a,Color32::LIGHT_BLUE),(self.cursor_b,Color32::YELLOW)]{let xx=x(lo+(hi-lo)*f);painter.line_segment([egui::pos2(xx,plot.top()),egui::pos2(xx,plot.bottom())],Stroke::new(1_f32,c));}
 ui.horizontal(|ui|{ui.small(format!("{lo:.9} s"));ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{ui.small(format!("{hi:.9} s"));});});
 ui.add(egui::Slider::new(&mut self.cursor_a,0.0..=1.0).text("A"));ui.add(egui::Slider::new(&mut self.cursor_b,0.0..=1.0).text("B"));let dt=(self.cursor_a-self.cursor_b).abs()*(hi-lo);
 ui.label(format!("Δt = {dt:.9} s"));
 if dt>0.{ui.small(format!("1/Δt = {:.3} Hz ({})",1./dt,t("cursor interval, not measured frequency","imleç aralığı, ölçülen frekans değil")));}
 if ui.button(t("Copy measurement summary","Ölçüm özetini kopyala")).clicked(){ui.ctx().copy_text(format!("Source: {}\nChannel: {}\nWindow: {lo}..{hi} s\nSamples: {}\nMin: {}\nMax: {}\nPeak-to-peak: {}\nSample mean: {}\nSample RMS: {}\nCursor interval: {dt} s",self.path.as_ref().map(|p|p.display().to_string()).unwrap_or_default(),d.names[self.channel],ys.len(),s.min,s.max,s.max-s.min,s.mean,s.rms));}
 });
 }
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn valid_and_invalid(){let t=parse("Time,RC1,Vout\n0,0,1\n1,1,3\n2,0,5",',',1e-3,false).unwrap();assert_eq!(t.time,vec![0.,0.001,0.002]);let s=stats(&t.values[1]).unwrap();assert_eq!((s.min,s.max,s.mean),(1.,5.,3.));assert!((s.rms-(35_f64/3.).sqrt()).abs()<1e-12);assert!(parse("t,x\n1,0\n0,1",',',1.,false).is_err());assert!(parse("t,x\n0,NaN\n1,1",',',1.,false).is_err());assert!(parse("t,x\n0,1\n1,2,3",',',1.,false).is_err());let t=parse("t;\"V, output\"\n0;1,2\n1;3,4",';',1.,true).unwrap();assert_eq!(t.values[0],vec![1.2,3.4]);}
}
