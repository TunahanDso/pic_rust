use std::{
    io::{self, Read, Write},
    process::{Child, Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, SyncSender},
        Arc,
    },
    thread::{self, JoinHandle},
    time::Duration,
};

enum Source {
    Serial(Arc<AtomicBool>, Option<JoinHandle<()>>),
    Simulator(Child, tempfile::NamedTempFile),
}
pub struct Stream {
    source: Source,
    rx: Receiver<String>,
}
fn read_stream(mut input: impl Read, stop: Arc<AtomicBool>, tx: SyncSender<String>) {
    let mut bytes = [0u8; 1024];
    while !stop.load(Ordering::Relaxed) {
        match input.read(&mut bytes) {
            Ok(0) => break,
            Ok(n) => {
                if tx
                    .send(String::from_utf8_lossy(&bytes[..n]).into_owned())
                    .is_err()
                {
                    break;
                }
            }
            Err(e)
                if matches!(
                    e.kind(),
                    io::ErrorKind::Interrupted | io::ErrorKind::TimedOut
                ) =>
            {
                continue
            }
            Err(e) => {
                let _ = tx.send(format!("\n{e}"));
                break;
            }
        }
    }
}
impl Stream {
    pub fn serial(port: &str, baud: u32) -> Result<Self, String> {
        let input = serialport::new(port.trim(), baud)
            .timeout(Duration::from_millis(100))
            .open()
            .map_err(|e| e.to_string())?;
        let (tx, rx) = mpsc::sync_channel(64);
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let worker = thread::spawn(move || read_stream(input, flag, tx));
        Ok(Self {
            source: Source::Serial(stop, Some(worker)),
            rx,
        })
    }
    pub fn simulator(hex: &str) -> Result<Self, String> {
        let mut image = tempfile::Builder::new()
            .suffix(".hex")
            .tempfile()
            .map_err(|e| e.to_string())?;
        image.write_all(hex.as_bytes()).map_err(|e| e.to_string())?;
        image.flush().map_err(|e| e.to_string())?;
        let mut child = Command::new("simavr")
            .args(["-m", "atmega328p", "-f", "16000000"])
            .arg(image.path())
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("simavr: {e}"))?;
        let (tx, rx) = mpsc::sync_channel(64);
        let out = child.stdout.take().unwrap();
        let err = child.stderr.take().unwrap();
        let stdout_tx = tx.clone();
        thread::spawn(move || read_stream(out, Arc::default(), stdout_tx));
        thread::spawn(move || read_stream(err, Arc::default(), tx));
        Ok(Self {
            source: Source::Simulator(child, image),
            rx,
        })
    }
    pub fn poll(&mut self, log: &mut String) -> bool {
        for _ in 0..64 {
            match self.rx.try_recv() {
                Ok(s) => log.push_str(&s),
                Err(mpsc::TryRecvError::Empty) => break,
                Err(mpsc::TryRecvError::Disconnected) => {
                    if let Source::Simulator(child, _) = &mut self.source {
                        if let Ok(Some(status)) = child.try_wait() {
                            log.push_str(&format!("\nsimavr: {status}"));
                        }
                    }
                    log.push_str("\n■");
                    return false;
                }
            }
        }
        if log.len() > 32768 {
            let mut start = log.len() - 24576;
            while !log.is_char_boundary(start) {
                start += 1;
            }
            log.drain(..start);
        }
        true
    }
}
impl Drop for Stream {
    fn drop(&mut self) {
        // Release blocked senders before waiting for the serial port to close.
        self.rx = mpsc::channel().1;
        match &mut self.source {
            Source::Serial(stop, worker) => {
                stop.store(true, Ordering::Relaxed);
                if let Some(w) = worker.take() {
                    let _ = w.join();
                }
            }
            Source::Simulator(child, _image) => {
                let _ = child.kill();
                let _ = child.wait();
            }
        }
    }
}
#[derive(Default)]
pub struct Lab {
    pub open: bool,
    pub ports: Vec<String>,
    pub stream: Option<Stream>,
    pub log: String,
    pub baud: usize,
    pub erase_confirm: bool,
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use serialport::{SerialPort, TTYPort};

    #[test]
    #[ignore = "requires simavr on PATH"]
    fn firmware_uart_reaches_simulator_console() {
        // ATmega328P program enables TX, waits for UDRE, writes "OK" and a newline.
        let image = ":1000000008e00093c1000091c00005fffccf0fe4a1
:100010000093c6000091c00005fffccf0be40093e5
:10002000c6000091c00005fffccf0ae00093c600a7
:02003000ffcf00
:00000001FF
";
        let mut stream = Stream::simulator(image).unwrap();
        let mut log = String::new();
        for _ in 0..150 {
            stream.poll(&mut log);
            if log.contains("OK") {
                return;
            }
            thread::sleep(Duration::from_millis(20));
        }
        panic!("No UART message: {log}");
    }

    #[test]
    fn monitor_reads_and_releases_port() {
        let (mut master, slave) = TTYPort::pair().unwrap();
        let port = slave.name().unwrap();
        drop(slave);
        let mut stream = Stream::serial(&port, 9600).unwrap();
        master.write_all(b"ADC=17\n").unwrap();
        let mut log = String::new();
        for _ in 0..100 {
            stream.poll(&mut log);
            if log.contains("ADC=17") {
                break;
            }
            thread::sleep(Duration::from_millis(10));
        }
        assert!(log.contains("ADC=17"));
        drop(stream);
        assert!(Stream::serial(&port, 9600).is_ok());
    }
}

use crate::{avr, loc, Ide};
use eframe::egui;
impl Ide {
    pub(super) fn lab_window(&mut self, ctx: &egui::Context) {
        if !self.lab.open {
            return;
        }
        let mut open = true;
        let tr = self.settings.turkish;
        let t = |en, tr_text| loc(tr, en, tr_text);
        crate::workbench_style::window(ctx, t("Device lab", "Cihaz laboratuvarı"))
            .open(&mut open)
            .default_width(550.0)
            .show(ctx, |ui| {
                ui.heading(avr::label(&self.selected_target));
                let idle = self.lab.stream.is_none()
                    && self.shell.upload_job.is_none()
                    && self.suite.programming.program_job.is_none();
                if avr::is_avr(&self.selected_target) {
                    ui.label(t(
                        "AVR simulation requires simavr on PATH.",
                        "AVR simülasyonu için simavr PATH üzerinde olmalı.",
                    ));
                    if ui
                        .add_enabled(
                            idle && self.shell.avr_hex.is_some(),
                            egui::Button::new(t(
                                "Simulate latest build",
                                "Son derlemeyi simüle et",
                            )),
                        )
                        .clicked()
                    {
                        if let Some(hex) = &self.shell.avr_content {
                            self.launch_stream(Stream::simulator(hex));
                        }
                    }
                } else if ui
                    .button(t("Open PIC simulator", "PIC simülatörünü aç"))
                    .clicked()
                {
                    self.suite.simulation.debug = true;
                }
                ui.separator();
                ui.strong(t("Live serial output", "Canlı seri çıktı"));
                ui.add_enabled_ui(idle, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(t("Port", "Port"));
                        if ui
                            .text_edit_singleline(&mut self.shell.serial_port)
                            .changed()
                        {
                            self.shell.upload_confirm = false;
                        }
                    });
                    if ui
                        .button(t("Find serial ports", "Seri portları tara"))
                        .clicked()
                    {
                        match serialport::available_ports() {
                            Ok(ports) => {
                                self.lab.ports = ports.into_iter().map(|p| p.port_name).collect();
                                if self.lab.ports.is_empty() {
                                    self.lab.log = t("No ports found", "Port bulunamadı").into();
                                }
                            }
                            Err(e) => self.lab.log = e.to_string(),
                        }
                    }
                    ui.horizontal_wrapped(|ui| {
                        for port in &self.lab.ports {
                            if ui
                                .selectable_label(self.shell.serial_port == *port, port)
                                .clicked()
                            {
                                self.shell.serial_port = port.clone();
                                self.shell.upload_confirm = false;
                            }
                        }
                    });
                    let speeds = [9600, 19200, 38400, 57600, 115200, 230400];
                    egui::ComboBox::from_label("Baud")
                        .selected_text(speeds[self.lab.baud].to_string())
                        .show_ui(ui, |ui| {
                            for (i, speed) in speeds.iter().enumerate() {
                                ui.selectable_value(&mut self.lab.baud, i, speed.to_string());
                            }
                        });
                    if ui.button(t("Connect", "Bağlan")).clicked() {
                        self.launch_stream(Stream::serial(
                            &self.shell.serial_port,
                            speeds[self.lab.baud],
                        ));
                    }
                });
                if let Some(stream) = &mut self.lab.stream {
                    let active = stream.poll(&mut self.lab.log);
                    if ui.button(t("Stop", "Durdur")).clicked() || !active {
                        self.lab.stream = None;
                    }
                    ctx.request_repaint_after(std::time::Duration::from_millis(75));
                }
                egui::ScrollArea::vertical()
                    .stick_to_bottom(true)
                    .max_height(260.0)
                    .show(ui, |ui| {
                        ui.monospace(&self.lab.log);
                    });
            });
        self.lab.open = open;
        if !open {
            self.lab.stream = None;
        }
    }
    fn launch_stream(&mut self, result: Result<Stream, String>) {
        match result {
            Ok(stream) => {
                self.lab.log.clear();
                self.lab.stream = Some(stream);
            }
            Err(err) => self.lab.log = err,
        }
    }
}
