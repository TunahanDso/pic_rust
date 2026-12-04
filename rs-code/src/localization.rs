//! Presentation-only localization. Raw diagnostics remain unchanged for parsers and reports.
const EXACT:&[(&str,&str)]=&[
("Read","Oku"),("BlankCheck","Boşluk kontrolü"),("Program","Programlama"),("Verify","Doğrulama"),("Erase","Silme"),("Discover","Tarama"),("Diagnose","Teşhis"),
("=== Read target into HEX (no memory write requested) ===","=== Hedef belleği HEX olarak oku (yazma yok) ==="),
("=== Blank check (no memory write requested) ===","=== Boş bellek kontrolü (yazma yok) ==="),
("Read result lacks explicit success evidence.","Bellek okuma işlemi için açık başarı kanıtı yok."),
("Read failure or code protection reported.","Bellek okuma hatası veya kod koruması bildirildi."),
("Target read reported successful; HEX checksum validated. Backup completeness not independently proven.","Bellek okuma başarılı bildirildi; HEX checksum doğrulandı. Yedeğin eksiksizliği bağımsız olarak doğrulanmadı."),
("Target reported not blank or blank check failed. No erase requested.","Hedef boş değil veya kontrol başarısız. Silme istenmedi."),
("Blank check result ambiguous; no blank status asserted.","Boşluk kontrolü belirsiz; bellek boş kabul edilmedi."),
("Blank check reported successful; no erase requested.","Boş bellek kontrolü başarılı bildirildi; silme istenmedi."),

("Save or reload hardware draft before changing project","Proje değiştirmeden önce donanım taslağını kaydet veya yeniden yükle."),

("Device Erased...","Cihaz belleği silindi."),
("Erasing...","Bellek siliniyor..."),
("Erase successful","Silme başarılı."),
("Programming...","Programlanıyor..."),
("Programming/Verify complete","Programlama ve dahili doğrulama tamamlandı."),
("Verification successful.","Doğrulama başarılı."),
("PICKIT3 Program Report","PICkit 3 programlama raporu"),
("PK3 Verify Report","PICkit 3 doğrulama raporu"),
("configuration memory","Yapılandırma belleği"),
("EEData memory","EEPROM veri belleği"),
("User Id Memory","Kullanıcı kimliği belleği"),
("The following memory area(s) will be programmed:","Aşağıdaki bellek alanları programlanacak:"),
("The following memory areas(s) will be verified:","Aşağıdaki bellek alanları doğrulanacak:"),

("Programmer discovered; target not contacted.","Programlayıcı bulundu; hedef mikrodenetleyiciye henüz erişilmedi."),
("Programmer and device ID passed. No memory write requested. PICkit/IPECMD manages target power; no independent numeric VDD measurement is implied. Manual measurement optional.","Programlayıcı ve cihaz kimliği doğrulandı. Belleğe yazma yapılmadı. Beslemeyi PICkit/IPECMD yönetiyor; bağımsız sayısal VDD ölçümü doğrulanmadı. Manuel ölçüm isteğe bağlı."),
("Programmer and device ID passed. No memory write requested. External supply measurement is operator-reported.","Programlayıcı ve cihaz kimliği doğrulandı. Belleğe yazma yapılmadı. Harici besleme ölçümü kullanıcı tarafından bildirildi."),
("Program and independent verification reported successful; runtime test still required.","Programlama ve bağımsız doğrulama başarılı bildirildi; fiziksel çalışma testi henüz gerekli."),
("Verification reported successful; runtime not tested.","Doğrulama başarılı bildirildi; fiziksel çalışma testi yapılmadı."),
("Erase reported successful; blank check not performed.","Silme başarılı bildirildi; boş bellek kontrolü yapılmadı."),
("Target Device ID absent or ambiguous in tool output; no write authorized.","Araç çıktısında hedef cihaz kimliği yok veya belirsiz; yazmaya izin verilmedi."),
("Conflicting or out-of-range Device Revision ID; no write authorized.","Cihaz revizyonu çelişkili veya aralık dışında; yazmaya izin verilmedi."),
("Reported revision conflicts with raw Device ID; no write authorized.","Bildirilen revizyon ham cihaz kimliğiyle çelişiyor; yazmaya izin verilmedi."),
("Programming result ambiguous; separate verification not started. Inspect output.","Programlama sonucu belirsiz; bağımsız doğrulama başlatılmadı. Çıktıyı incele."),
("No explicit verification success marker; target state unknown. Do not claim verified.","Açık doğrulama başarı işareti yok; hedef durumu bilinmiyor. Doğrulama başarılı sayılmadı."),
("Erase result not confirmed by explicit tool success marker. State unknown.","Silme sonucu açık başarı işaretiyle doğrulanmadı. Durum bilinmiyor."),
("No programmer connected.","Bağlı programlayıcı yok."),
("No standard installation found. Choose ipecmd.exe manually.","Standart kurulum bulunamadı. ipecmd.exe dosyasını elle seç."),
("Explicit write/erase authorization required","Yazma/silme için açık kullanıcı onayı gerekli."),
("Confirm ICSP, common ground, only one power source and no competing IPE client.","ICSP, ortak GND, tek besleme ve başka IPE istemcisi olmadığını doğrula."),
("Tool-supplied power is currently qualified for PICkit 3 only.","Programlayıcı beslemesi şu anda yalnız PICkit 3 için destekleniyor."),
("PICkit power requires isolated low-current target; disconnect LCD/backlight, motors and external supplies. Confirm load below 30 mA (RS Code policy <=20 mA).","PICkit beslemesi için izole düşük akımlı hedef gerekli. LCD/arka ışık, motor ve harici beslemeyi ayır. RS Code sınırı 20 mA."),
("Optional measured VDD is invalid; clear the entry or enter a real measurement","İsteğe bağlı VDD ölçümü geçersiz; alanı boş bırak veya gerçek ölçümü gir."),
("External 5 V lab policy: measure 4.75–5.25 V.","Harici 5 V besleme için 4,75–5,25 V ölçümü gerekli."),
("Enter measured target voltage","Ölçülen hedef gerilimini gir."),
("Enter requested PICkit voltage","İstenen PICkit gerilimini gir."),
("Measured VDD must be 4.75–5.25 V and within 0.25 V of setpoint; use external supply if unstable.","Ölçülen VDD 4,75–5,25 V aralığında ve ayar değerinden en çok 0,25 V farklı olmalı; kararsızsa harici besleme kullan."),
("PICkit requested voltage must be 4.75–5.00 V for this 5 V lab profile.","Bu 5 V laboratuvar profilinde PICkit ayarı 4,75–5,00 V olmalı."),
("Cannot recognize installed IPECMD help; inspect installation.","Kurulu IPECMD yardım çıktısı tanınamadı; kurulumu kontrol et."),
("IPECMD version banner and installation folder disagree; choose a consistent official installation.","IPECMD sürüm bildirimi ile kurulum klasörü uyuşmuyor; tutarlı resmî kurulumu seç."),
("Cannot establish PICkit 3 compatible IPE version; select official v6.20 installation.","PICkit 3 uyumlu IPE sürümü doğrulanamadı; resmî v6.20 kurulumunu seç."),
("Probe-power mode requires IPECMD 6.20 advertising W; otherwise use external power.","PICkit besleme modu için W seçeneğini destekleyen IPECMD 6.20 gerekli; aksi halde harici besleme kullan."),
("CLI lacks HEX file option; operation blocked.","Komut satırı HEX dosyası seçeneğini desteklemiyor; işlem engellendi."),
("CLI lacks OV device ID verification before program; programming blocked.","Komut satırı programlama öncesi OV cihaz kimliği doğrulamasını desteklemiyor; yazma engellendi."),
("CLI lacks verify option; programming blocked.","Komut satırı doğrulama seçeneğini desteklemiyor; programlama engellendi."),
("CLI lacks OL release option; uncheck release after verification.","OL resetten çıkarma seçeneği desteklenmiyor; ilgili onayı kaldır."),
("Default PICkit identity is ambiguous; disconnect all other programmers.","Varsayılan PICkit kimliği belirsiz; diğer programlayıcıları ayır."),
("Default PICkit identity without a recognized tool list.","Varsayılan PICkit kimliği var ancak geçerli araç listesi yok."),
("Worker disconnected; hardware state unknown. Inspect before retry.","Arka plan işlemcisi bağlantısı kesildi; donanım durumu bilinmiyor. Yeniden denemeden önce incele."),
("Tool output exceeded safety limit; result unknown","Araç çıktısı güvenlik sınırını aştı; sonuç bilinmiyor."),
("Build and export native HEX first","Önce yerleşik derleyiciyle derle ve HEX dosyasını dışa aktar."),
("Unsupported target","Desteklenmeyen hedef"),
("Unsupported programmer selection","Desteklenmeyen programlayıcı seçimi"),
("Unsupported programmer","Desteklenmeyen programlayıcı"),
("No audited device ID profile","Doğrulanmış cihaz kimliği profili yok."),
("HEX too large or non-ASCII","HEX çok büyük veya ASCII dışı karakter içeriyor."),
("Data after EOF","Dosya sonu (EOF) kaydından sonra veri var."),
("Malformed HEX record","Hatalı HEX kaydı."),
("Overlapping HEX records","Çakışan HEX kayıtları."),
("Missing EOF or reset vector","EOF veya reset vektörü eksik."),
("Invalid hex digit","Geçersiz hexadecimal rakam."),
("HEX record missing colon","HEX kaydında iki nokta eksik."),
("Missing firmware snapshot","Firmware oturum kopyası eksik."),
("Open a .trs project first","Önce bir .trs projesi aç."),
("Open or create a source file first","Önce kaynak dosyası aç veya oluştur."),
("Combined source exceeds 1 MB","Birleşik kaynak 1 MB sınırını aşıyor."),
("Source exceeds 1 MB build limit","Kaynak 1 MB derleme sınırını aşıyor."),
("Source exceeds 1 MB","Kaynak 1 MB sınırını aşıyor."),
("Save or reload the hardware draft before F5","F5 öncesi donanım taslağını kaydet veya yeniden yükle."),
("Saved hardware model and source passed modeled checks (not physical validation)","Kaydedilen donanım modeli ve kaynak model kontrollerinden geçti (fiziksel doğrulama değildir)."),
("Generated matching firmware in entry editor; save and build F5","Uygun firmware giriş düzenleyicisinde oluşturuldu; kaydet ve F5 ile derle."),
("Build Arduino project successfully first","Önce Arduino projesini başarıyla derle."),
("Use .hex extension",".hex uzantısını kullan."),
("HEX changed on disk; rebuild","Diskteki HEX değişti; yeniden derle."),
("HEX changed; rebuild","HEX değişti; yeniden derle."),
("missing fn main","fn main giriş fonksiyonu eksik"),
("assignment to immutable variable","Değiştirilemez değişkene atama (let mut gerekli)"),
("select an element or field","Bir eleman veya alan seç."),
("Target power / VDD","Hedef beslemesi / VDD"),
("Electrical fault","Elektriksel hata"),
("Device ID error","Cihaz kimliği hatası"),
("Experimental write and verify reported by IPECMD; physical identity unverified. Firmware validity and runtime are NOT established.","IPECMD deneysel yazma ve doğrulama bildirdi; fiziksel kimlik doğrulanmadı. Firmware geçerliliği ve fiziksel çalışma kanıtlanmadı."),
("Target supply/connection error","Hedef besleme/bağlantı hatası"),
("Programmer firmware error","Programlayıcı firmware hatası"),
("Tool/version incompatibility","Araç/sürüm uyumsuzluğu"),
("Connection/USB error","Bağlantı/USB hatası"),
("Verify failed","Doğrulama başarısız"),
("Operation failed","İşlem başarısız"),
("Recognized failure evidence in transcript; success is not established.","Kayıtta hata kanıtı bulundu; başarı doğrulanmadı."),
("Verification failed or was blocked by an earlier fault. Firmware validity is not established.","Doğrulama başarısız oldu veya önceki hata tarafından engellendi; firmware geçerliliği doğrulanmadı."),
("Resolve the earlier fault and perform fresh physical diagnosis before verification.","Önceki hatayı gider ve doğrulama öncesi fiziksel teşhisi yeniden çalıştır."),
("Disconnect power before changing wiring. Isolate the MCU, inspect supply and ground, measure VDD at the PIC pins. Use a regulated external supply if unstable.","Bağlantıları değiştirmeden önce enerjiyi kes. MCU'yu izole et, besleme ve GND'yi kontrol et, PIC pinlerinde VDD'yi ölç. Kararsızsa regüle harici besleme kullan."),
("Disconnect target power safely; check for shorts and excess load, disconnect LCD/backlight and other peripherals, use direct USB/data cable, or use one regulated external supply. Do not override the tool's voltage fault.","Hedef beslemesini güvenle kes; kısa devre ve aşırı yükü kontrol et, LCD/arka ışığı ve çevre birimlerini ayır, doğrudan USB veri kablosu veya tek regüle harici kaynak kullan. Gerilim hatasını atlama."),
("Power off immediately; check shorts and wiring before reconnecting.","Enerjiyi hemen kes; yeniden bağlamadan kısa devre ve kabloları kontrol et."),
("Check actual PIC marking, RB6/PGC, RB7/PGD, MCLR/VPP and both VDD/VSS pairs.","PIC üzerindeki modeli, RB6/PGC, RB7/PGD, MCLR/VPP ve iki VDD/VSS çiftini kontrol et."),
("Measure VDD to VSS with multimeter; use one external supply and common ground.","VDD–VSS gerilimini ölç; tek harici besleme ve ortak GND kullan."),
("Close other tools and consult Microchip's supported recovery procedure; no automatic firmware flash.","Diğer araçları kapat ve Microchip'in desteklenen kurtarma prosedürünü incele; otomatik firmware yazılmaz."),
("Use supported IPE and inspect the installed CLI help.","Desteklenen IPE sürümünü kullan ve kurulu komut satırı yardımını incele."),
("Close MPLAB GUI, check data cable, USB port and programmer detection.","MPLAB arayüzünü kapat; veri kablosunu, USB portunu ve programlayıcı algılamasını kontrol et."),
("Do not mark firmware valid. Check power and ICSP; diagnose again before any write.","Firmware'i geçerli sayma. Besleme ve ICSP'yi kontrol et; yazmadan önce yeniden teşhis yap."),
("Inspect raw output; do not retry or erase automatically.","Ham çıktıyı incele; otomatik tekrar deneme veya silme yapma."),
("Release check completed","Sürüm kontrolü tamamlandı."),
("No RS Code release tags found for this channel","Bu kanal için RS Code sürüm etiketi bulunamadı."),
("Update worker disconnected","Güncelleme işlemi bağlantısı kesildi."),
("Operation Succeeded","İşlem başarılı."),
("Connection Failed.","Bağlantı başarısız."),
("Program Succeeded.","Programlama başarılı."),
("Programming complete","Programlama tamamlandı."),
("Verify Succeeded.","Doğrulama başarılı."),
("Verify failed","Doğrulama başarısız."),
("Available Tool List","Kullanılabilir programlayıcı listesi"),
("Connecting to MPLAB PICkit 3...","MPLAB PICkit 3'e bağlanılıyor..."),
("Bootloader download complete","Bootloader indirme tamamlandı."),
("RS download complete","RS indirme tamamlandı."),
("AP download complete","AP indirme tamamlandı."),
("Programming download...","İndirilen firmware yazılıyor..."),
("Currently loaded firmware on PICkit 3","PICkit 3 üzerinde yüklü firmware"),
("=== Installed CLI help ===","=== Kurulu komut satırı yardımı ==="),
("=== USB programmer discovery ===","=== USB programlayıcı taraması ==="),
("=== Read physical Device ID (no memory write requested) ===","=== Fiziksel cihaz kimliği okuma (belleğe yazılmaz) ==="),
("=== Program (may erase flash and EEPROM) ===","=== Programlama (Flash ve EEPROM silinebilir) ==="),
("=== Independent memory verification ===","=== Bağımsız bellek doğrulaması ==="),
("=== Explicit erase ===","=== Onaylı bellek silme ===")
];
const PREFIX:&[(&str,&str)]=&[
("Project folder already exists: ","Proje klasörü zaten var: "),
("Cannot create project folder: ","Proje klasörü oluşturulamadı: "),
("Project creation incomplete at ","Proje oluşturma tamamlanamadı; konum: "),

("IPECMD not found: ","IPECMD bulunamadı: "),
("IPECMD launch failed: ","IPECMD başlatılamadı: "),
("IPECMD wait error: ","IPECMD bekleme hatası: "),
("IPECMD exit ","IPECMD çıkış kodu "),
("IPECMD discovery exit ","IPECMD tarama çıkış kodu "),
("Wrong physical device: ","Yanlış fiziksel cihaz: "),
("IPECMD reported a different target: ","IPECMD farklı hedef bildirdi: "),
("Invalid physical Device ID ","Geçersiz fiziksel cihaz kimliği "),
("Expected exactly one identifiable ","Tek tanımlanabilir programlayıcı bekleniyor: "),
("HEX length/checksum failure at line ","HEX uzunluk/checksum hatası, satır "),
("Unexpected byte address ","Beklenmeyen bayt adresi "),
("Unexpected configuration word at ","Beklenmeyen yapılandırma sözcüğü, adres "),
("Programmer-reported measured VDD ","Programlayıcının bildirdiği ölçülen VDD "),
("VDD mismatch: ","VDD uyuşmazlığı: "),
("Timeout after ","Zaman aşımı: "),
("Cannot acquire programmer session lock ","Programlayıcı oturum kilidi alınamadı: "),
("Session lock retained: ","Oturum kilidi korundu: "),
("Physical device match: ","Fiziksel cihaz eşleşmesi: "),
("Selected programmer: ","Seçilen programlayıcı: "),
("IPE version evidence: ","IPE sürüm kanıtı: "),
("PICkit 3 power requested: ","PICkit 3 besleme isteği: "),
("External supply; ","Harici besleme; "),
("Exit Some(","Çıkış kodu ("),
("Exit None","Çıkış kodu yok"),
("Firmware Suite Version","Firmware paket sürümü"),
("Firmware type","Firmware türü"),
("DFP Version Used : ","Kullanılan DFP sürümü: "),
("Device Revision ID = ","Cihaz revizyon kimliği = "),
("Programmer to target power is enabled - VDD = ","Programlayıcı hedef beslemesi açık — VDD ayarı = "),
("Now Downloading new Firmware for target device: ","Hedef cihaz için yeni firmware indiriliyor: "),
("unknown variable ","Bilinmeyen değişken: "),
("unknown function ","Bilinmeyen fonksiyon: "),
("unsupported ","Desteklenmeyen: "),
("expected ","Beklenen: "),
("Unknown ","Bilinmeyen: "),
("Cannot ","Yapılamıyor: ")
];
pub fn message(input:&str,tr:bool)->String{
 if !tr{return input.to_owned();}
 if input.contains('\n'){return input.lines().map(|l|message(l,true)).collect::<Vec<_>>().join("\n");}
 if let Some(s)=input.strip_prefix("HATA: ").or_else(||input.strip_prefix("ERROR: ")){return format!("HATA: {}",message(s,true));}
 if let Some(s)=input.strip_prefix("RESULT: "){return format!("SONUÇ: {}",message(s,true));}
 if let Some((_,v))=EXACT.iter().find(|(k,_)|*k==input){return (*v).into();}
 if let Some(model)=input.strip_prefix("Target device ").and_then(|s|s.strip_suffix(" found.")){return format!("Hedef cihaz {model} bulundu.");}
 if let Some(s)=input.strip_suffix(" words"){if s.chars().all(|c|c.is_ascii_digit()||c==' '||c=='/'){return format!("{s} sözcük");}}
 if let Some((head,tail))=input.split_once(": "){
  if let Some((_,v))=EXACT.iter().find(|(k,_)|*k==head){return format!("{v}: {}",message(tail,true));}
 }
 if let Some((_,v))=EXACT.iter().find(|(k,_)|input.starts_with(*k)&&input[k.len()..].starts_with(' ')){return format!("{v} [Özgün ayrıntı: {input}]");}
 for (en,translation) in PREFIX{if let Some(rest)=input.strip_prefix(*en){return format!("{translation}{rest}");}}
 input.to_owned()
}
/// Show a readable transcript, hiding only the verbose external help table.
pub fn session(input:&str,tr:bool)->String{
 if !tr{return input.to_owned();}
 let mut help=false;let mut out=Vec::new();
 for l in input.lines(){
  if l=="=== Installed CLI help ==="{help=true;out.push(message(l,tr));out.push("IPECMD seçenek tablosu ham teknik kayıtta korunuyor.".into());continue;}
  if help{if l.starts_with("IPE version evidence:")||l.starts_with("===")||l.starts_with("RESULT:"){help=false;}else{continue;}}
  out.push(message(l,tr));
 }
 out.join("\n")
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn translations_preserve_evidence(){
  let raw="Target device PIC16F887 found.\nDevice Revision ID = 2\nOperation Succeeded";
  assert_eq!(session(raw,false),raw);let tr=session(raw,true);assert!(tr.contains("PIC16F887 bulundu"));assert!(tr.contains("revizyon kimliği = 2"));assert!(tr.contains("İşlem başarılı"));
  assert_eq!(message("unknown variable speed",true),"Bilinmeyen değişken: speed");
  assert_eq!(message("C:\\test\\Program Succeeded.rs",true),"C:\\test\\Program Succeeded.rs");
  assert!(message("HATA: missing fn main",true).contains("giriş fonksiyonu"));
  let h=session("=== Installed CLI help ===\nlong help\nRESULT: Programmer discovered; target not contacted.",true);assert!(!h.contains("long help"));assert!(h.contains("Programlayıcı bulundu"));
 }
}
