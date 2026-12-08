use eframe::egui::{Color32, FontId, text::{LayoutJob,TextFormat}};
pub fn highlight(source:&str, size:f32, dark:bool, normal:Color32)->LayoutJob {
    let mut job=LayoutJob::default();
    let colors=if dark {
        [Color32::from_rgb(198,150,230),Color32::from_rgb(108,183,160),Color32::from_rgb(235,180,100),Color32::from_rgb(117,168,235)]
    }else{
        [Color32::from_rgb(115,35,155),Color32::from_rgb(34,120,80),Color32::from_rgb(150,75,0),Color32::from_rgb(20,75,160)]
    };
    let kw=["fn","let","mut","loop","while","if","else","break","return","true","false","match","use","pub","struct","enum"];
    let intrinsic=["gpio_high","gpio_low","delay_ms","read_reg","write_reg","wrapping_add","wrapping_sub"];
    let mut i=0;
    while i<source.len(){
        let rest=&source[i..];
        let c=rest.chars().next().unwrap();
        let (n,color)=if rest.starts_with("//"){
            (rest.find('\n').unwrap_or(rest.len()),colors[1])
        }else if rest.starts_with("/*"){
            (rest[2..].find("*/").map(|n|n+4).unwrap_or(rest.len()),colors[1])
        }else if c=='"' {
            let mut n=1;let mut escape=false;
            for ch in rest[1..].chars(){n+=ch.len_utf8();if ch=='"' && !escape{break;}if escape{escape=false;}else{escape=ch=='\\';}}
            (n,colors[2])
        }else if c.is_ascii_digit(){
            let n=rest.find(|x:char|!(x.is_ascii_alphanumeric()||x=='_')).unwrap_or(rest.len());
            (n,colors[2])
        }else if c.is_alphabetic()||c=='_'{
            let n=rest.find(|x:char|!(x.is_alphanumeric()||x=='_')).unwrap_or(rest.len());
            let w=&rest[..n];(n,if kw.contains(&w){colors[0]}else if intrinsic.contains(&w)||rustpic::HAL_INTRINSICS.iter().any(|(n,_)|*n==w)||["u8","u16","u32","bool"].contains(&w){colors[3]}else{normal})
        }else{(c.len_utf8(),normal)};
        job.append(&rest[..n],0.0,TextFormat{font_id:FontId::monospace(size),color,..Default::default()});
        i+=n;
    }
    job.wrap.max_width=f32::INFINITY;
    job
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn preserves_text(){let s="fn main(){// Türkçe\n let x:u8=42; /* test */}";assert_eq!(highlight(s,14.0,true,Color32::WHITE).text,s);}
}
