use eframe::egui::{self, Color32, Pos2, Stroke};
use rustpic::simulator::Machine;
use std::collections::BTreeMap;

pub struct View {
    angle: f32,
    zoom:f32,
    labels:bool,
    selected: usize,
    nets: BTreeMap<String, String>,
    reference: String,
    status: String,
}
impl Default for View{fn default()->Self{Self{angle:0.,zoom:1.,labels:true,selected:1,nets:BTreeMap::new(),reference:"U1".into(),status:String::new()}}}
pub(crate) fn parse(text: &str) -> Result<BTreeMap<String, String>, String> {
    if text.len()>2_000_000{return Err("Netlist exceeds 2 MB".into());}
    if text
        .trim_start()
        .starts_with("ISIS SCHEMATIC DESCRIPTION FORMAT")
    {
        return parse_sdf(text);
    }
    if text.len()>2_000_000{return Err("Netlist exceeds 2 MB".into());}
    let mut pins = BTreeMap::new();
    let mut net = None;
    for line in text.lines().map(str::trim).filter(|s| !s.is_empty()) {
        if line.starts_with('*') {
            let mut fields = line.split_whitespace();
            net = match fields
                .next()
                .unwrap()
                .trim_matches('*')
                .to_ascii_uppercase()
                .as_str()
            {
                "SIGNAL" | "SIG" => Some(fields.collect::<Vec<_>>().join(" ")),
                _ => None,
            };
        } else if let Some(name) = &net {
            for pin in line.split_whitespace() {
                if !pin.contains('.') || name.is_empty() {
                    return Err(format!("Geçersiz bağlantı: {line}"));
                }
                if pins.insert(pin.to_uppercase(), name.clone()).is_some() {
                    return Err(format!("Tekrarlı bağlantı: {pin}"));
                }
            }
        }
    }
    if pins.is_empty() {
        Err("PADS ASCII netlist içinde bağlantı bulunamadı.".into())
    } else {
        Ok(pins)
    }
}
fn parse_sdf(text: &str) -> Result<BTreeMap<String, String>, String> {
    let mut lines = text
        .lines()
        .map(str::trim)
        .skip_while(|l| !l.starts_with("*NETLIST,"));
    let count = |s: &str| {
        s.trim()
            .parse::<usize>()
            .map_err(|_| format!("Geçersiz SDF sayısı: {s}"))
    };
    let header = lines.next().ok_or("SDF NETLIST eksik")?;
    let nets = count(header.split_once(',').unwrap().1)?;
    let mut lines = lines.filter(|l| !l.is_empty());
    let mut result = BTreeMap::new();
    for _ in 0..nets {
        let mut line = lines.next().ok_or("SDF eksik hat")?.split(',');
        let name = line.next().unwrap();
        let ends = count(line.next().ok_or("SDF uç sayısı eksik")?)?;
        for _ in 0..ends {
            let row = lines.next().ok_or("SDF eksik bağlantı")?;
            let mut fields = row.split(',');
            let part = fields.next().unwrap();
            let kind = fields.next().ok_or("SDF uç tipi eksik")?;
            let endpoint = match fields.next() {
                Some(pin) => format!("{part}.{pin}"),
                None => format!("{part} ({kind})"),
            };
            if name.is_empty()||result.insert(endpoint.to_uppercase(),name.into()).is_some(){return Err("Duplicate or empty SDF net endpoint".into());}
        }
    }
    if result.is_empty() {
        return Err("SDF boş".into());
    }
    Ok(result)
}
fn gpio(wide: bool, p: usize) -> Option<(u16, usize)> {
    match (wide, p) {
        (_, 2..=7) => Some((5, p - 2)),
        (true, 15..=18) => Some((7, p - 15)),
        (true, 19..=22) => Some((8, p - 19)),
        (true, 23..=26) => Some((7, p - 19)),
        (true, 27..=30) => Some((8, p - 23)),
        (true, 33..=40) => Some((6, p - 33)),
        (false, 11..=18) => Some((7, p - 11)),
        (false, 21..=28) => Some((6, p - 21)),
        _ => None,
    }
}
impl View {
    pub fn set_mapping(&mut self,nets:BTreeMap<String,String>,reference:String){self.nets=nets;self.reference=reference;self.status=format!("{} endpoints / bağlantı ucu",self.nets.len());}
    pub fn show(&mut self, ui: &mut egui::Ui, m: &Machine,tr:bool) {
        let t=|en,translation|crate::loc(tr,en,translation);
        let wide = m.device.port_d;
        let n = if wide { 40 } else { 28 };
        ui.horizontal(|ui| {
            ui.label(format!("{} · DIP-{n}", m.device.id.to_uppercase()));
            ui.add(egui::Slider::new(&mut self.angle, -1.1..=1.1).text(t("Rotate","Döndür")));
            if ui.button(t("Reset view","Görünümü sıfırla")).clicked(){self.angle=0.;self.zoom=1.;}
        });
        ui.horizontal_wrapped(|ui|{ui.add(egui::Slider::new(&mut self.zoom,0.65..=1.25).text(t("Zoom","Yakınlaştır")));ui.checkbox(&mut self.labels,t("Pin numbers","Pin numaraları"));});
        ui.small(t("Projected package model; pin levels are virtual, not physical measurements.","İzdüşümlü paket modeli; pin seviyeleri sanaldır, fiziksel ölçüm değildir."));
        let (rect, response) = ui.allocate_exact_size(
            egui::vec2(ui.available_width().min(900.), 245.),
            egui::Sense::click_and_drag(),
        );
        let painter = ui.painter_at(rect);
        let center = rect.center();
        if response.dragged(){self.angle=(self.angle+ui.input(|i|i.pointer.delta().x)*0.006).clamp(-1.1,1.1);}
        let scale = (rect.width() / 28.).min(30.)*self.zoom;
        let a = self.angle + 0.18;
        let project = |x: f32, y: f32, z: f32| {
            Pos2::new(
                center.x + scale * (x * a.cos() - y * a.sin()),
                center.y + scale * (0.32 * (x * a.sin() + y * a.cos()) - z),
            )
        };
        let half = n as f32 / 4.;
        for (points, color) in [
            (
                [
                    (-half, -1.5, 0.),
                    (half, -1.5, 0.),
                    (half, 1.5, 0.),
                    (-half, 1.5, 0.),
                ],
                44,
            ),
            (
                [
                    (-half, 1.5, 0.),
                    (half, 1.5, 0.),
                    (half, 1.5, 0.65),
                    (-half, 1.5, 0.65),
                ],
                66,
            ),
            (
                [
                    (-half, -1.5, 0.65),
                    (half, -1.5, 0.65),
                    (half, 1.5, 0.65),
                    (-half, 1.5, 0.65),
                ],
                85,
            ),
        ] {
            painter.add(egui::Shape::convex_polygon(
                points.iter().map(|&(x, y, z)| project(x, y, z)).collect(),
                Color32::from_gray(color),
                Stroke::NONE,
            ));
        }
        for p in 1..=n {
            let front = p <= n / 2;
            let i = if front { p - 1 } else { n - p };
            let x = i as f32 - half + 0.5;
            let side = if front { 1. } else { -1. };
            let end = project(x, side * 2.5, -0.15);
            let color = match gpio(wide, p) {
                Some((port,b)) if m.memory(port+128)&(1<<b)!=0 => Color32::LIGHT_BLUE,
                Some((port, b)) if m.memory(port) & (1 << b) != 0 => Color32::LIGHT_GREEN,
                Some(_) => Color32::from_gray(150),
                None if (wide&&[11,32].contains(&p))||(!wide&&p==20)=>Color32::LIGHT_RED,
                None => Color32::GRAY,
            };
            painter.line_segment([project(x, side * 1.5, 0.25), end], Stroke::new(3., color));
            if self.labels{painter.text(end+egui::vec2(0.,if front{9.}else{-9.}),egui::Align2::CENTER_CENTER,p.to_string(),egui::FontId::monospace(9.),ui.visuals().text_color());}
            if p == 1 || p == self.selected {
                painter.circle_stroke(end, 5., Stroke::new(1., Color32::WHITE));
            }
            if response.clicked()
                && response
                    .interact_pointer_pos()
                    .is_some_and(|pos| pos.distance(end) < 9.)
            {
                self.selected = p;
            }
        }
        ui.horizontal(|ui| {
            if ui.button(t("Import Proteus / PADS netlist","Proteus / PADS netlist içe aktar")).clicked() {
                if let Some(p) = rfd::FileDialog::new()
                    .add_filter("Proteus SDF / PADS ASCII", &["sdf", "net", "asc", "txt"])
                    .pick_file()
                {
                    match crate::proteus_bridge::read_netlist(&p)
                    {
                        Ok(nets) => {
                            self.status = format!("{} bağlantı ucu", nets.len());
                            self.nets = nets;
                            if self.reference.is_empty() {
                                self.reference = "U1".into();
                            }
                        }
                        Err(e) => self.status = e,
                    }
                }
            }
            ui.label(t("PIC reference","PIC referansı"));
            ui.add(egui::TextEdit::singleline(&mut self.reference).desired_width(60.));
        });
        ui.small(&self.status);
        ui.horizontal_wrapped(|ui|{ui.colored_label(Color32::LIGHT_GREEN,t("Output HIGH","Çıkış HIGH"));ui.colored_label(Color32::LIGHT_BLUE,t("Input","Giriş"));ui.colored_label(Color32::GRAY,t("LOW / special","LOW / özel"));ui.colored_label(Color32::LIGHT_RED,"VDD");});
        ui.add(egui::Slider::new(&mut self.selected,1..=n).text(t("Selected pin","Seçili pin")));
        let p = self.selected.max(1).min(n);
        let state = gpio(wide, p)
            .map(|(port, b)| {
                format!(
                    "R{}{} = {} · {}",
                    (b'A' + (port - 5) as u8) as char,
                    b,
                    (m.memory(port) >> b) & 1,if m.memory(port+128)&(1<<b)!=0{t("INPUT","GİRİŞ")}else{t("OUTPUT","ÇIKIŞ")}
                )
            })
            .unwrap_or_else(|| if wide{crate::hardware::PINS[p-1].into()}else{t("Supply / special function","Besleme / özel işlev").into()});
        let net = self
            .nets
            .get(&format!("{}.{p}", self.reference.trim().to_uppercase()))
            .or_else(|| {
                let (port, bit) = gpio(wide, p)?;
                let prefix = format!("{}.", self.reference.trim().to_uppercase());
                let pin = format!("R{}{}", (b'A' + (port - 5) as u8) as char, bit);
                self.nets.iter().find_map(|(key, net)| {
                    key.strip_prefix(&prefix)
                        .filter(|label| label.split('/').any(|s| s == pin))
                        .map(|_| net)
                })
            });
        ui.label(format!(
            "Pin {p} · {state} · {}",
            net.map(String::as_str).unwrap_or("—")
        ));
        if let Some(name) = net {
            ui.small(
                self.nets
                    .iter()
                    .filter(|(_, v)| *v == name)
                    .map(|(k, _)| k.as_str())
                    .collect::<Vec<_>>()
                    .join("  "),
            );
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn probe() {
        let pins = parse("*SIGNAL* LED\nU1.19 D1.1\n*END*").unwrap();
        assert_eq!(pins["U1.19"], "LED");
        let imported=parse("ISIS SCHEMATIC DESCRIPTION FORMAT 6.1\n*NETLIST,1\nLED,2\nU1,PS,RD0\nD1,PS,A\n*GATES,0").unwrap();
        assert_eq!(imported["U1.RD0"], imported["D1.A"]);
        assert_eq!(gpio(true, 19), Some((8, 0)));
        assert_eq!(gpio(false, 21), Some((6, 0)));
    }
}
