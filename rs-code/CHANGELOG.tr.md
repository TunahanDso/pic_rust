# Sürüm geçmişi

## 5.0.0-beta.2.30 [candidate]

- ASP-02B: ortak Suite; SimulationSession (17 alan), ProgrammerSession (24) ve IntegrationSession (9) olarak ayrıldı. Sekiz mevcut kaynak dosyasında 306 alan erişimi taşındı. 50 alanın varsayılanları korundu.
- Derleme geçersizleştirmesi ilgili oturumlara devredildi: eski sanal makine/UART durumu ve programlama onayları temizlenir. Araç tercihleri, entegrasyon taslakları ve aktif iş sahipliği korunur; lab silme onayı Ide tarafından temizlenmeye devam eder. Yeni donanım işlemi yok.
- Oturum varsayılanları ve geçersizleştirme için headless regresyon eklendi, önceki suite ve viewport testleri korundu. Beta.2.29 dört CI başarılı; yeni aday bekliyor. RustPIC değişmedi; manuel GUI/fiziksel kabul yok.

## 5.0.0-beta.2.29 [candidate]

- ASP-02A: suite UI yerleşik simülatör, programlayıcı olay/UI ve isteğe bağlı entegrasyonlara ayrıldı; açık kare sırası ve erken dönüş korundu (programlayıcı engeli sonraki isteğe bağlı pencereleri atlar). suite_ui.rs 45396 → 543 bayt (koordinatör dosyasında %98.8 küçülme). Suite alanları/varsayılanları session_state.rs dosyasına taşındı, şema değişmedi.
- Simülasyon adım/reset/yükle, programlayıcı kontrolleri, Proteus/asistan sırası korundu; çalıştır/duraklat ve onay geçersizleştirmesi için headless regresyon eklendi. Mevcut GUI testleri korundu. Yeni donanım işlemi veya derleyici değişikliği yok.
- Beta.2.28 b3e7e42 dört CI başarılı; yeni aday bekliyor. Manuel GUI/fiziksel kabul açık.

## 5.0.0-beta.2.28 [candidate]

- Programlayıcı başlığı dar pencerelere uyar. Sekiz araç penceresinin sınırları ve proje oluşturma düğmesine kaydırarak erişim arayüz testleriyle denetlenir.

## 5.0.0-beta.2.27 [candidate]

- Araç pencereleri ekran alanına sığar. Formlar ve gezinme alanları kaydırılabilir. Tema seçimi dar alana uyarlanır. Çıktı panelinin yüksekliği görünür tutamaçla ayarlanır ve saklanır.

## 5.0.0-beta.2.26 [candidate]

- Başlangıçta son projeler, gezginde önce kaynak dosyalar. Derleme ve simülasyon komutları etiketlendi. Devre ve programlayıcıya doğrudan erişim, proje derleme hatasından ilgili dosyaya geçiş, seçili bağlantı uçlarının vurgulanması ve sıradaki kontrol edilmemiş hatta geçiş eklendi. Örnek derleme sonucu cihaza yazma durumunu gösterir.

## 5.0.0-beta.2.25 [candidate]

- ASP-01: davranışı koruyan masaüstü modül ayrımı: workspace_ui, dialogs_ui, tools_ui, suite_ui, settings_ui, app_runtime. main.rs 150384 → 32974 bayt (%78.1 küçülme); taşınan gövdeler üst modül görünürlüğü ve sarmalayıcı dışında aynen korunur. Yeni özellik, state şeması, donanım yetkisi veya çalışma sırası değişikliği amaçlanmaz.
- Mimari istikrar ve 5.x kapsam kilidi ana/çekirdek yol haritasına eklendi. Kanonik kılavuz bağlantıları doğrulandı; mevcut deneysel entegrasyonlar korunur, yeni platform genişlemesi ertelenir. RustPIC 0.2.0-beta.19 değişmedi.
- Beta.2.24 derleyici/AVR/Linux CI başarılı, incelemede Windows sürüyordu. Yeni aday CI bekliyor; manuel GUI ve donanım kabulü yok.

## 5.0.0-beta.2.24 [candidate]

- CEP-06B5: F887 UART Terminal Stüdyosu. Tek bayt HEX/ASCII RX zamanlama, isteğe bağlı FERR, alıcı modu/overrun/bekleyen çerçeve denetimi, tüketmeyen FIFO/register görünümü, nominal baud ve TX hattı/flag, RX/TX tanıları. Kurtarma firmware'e ait.
- Tamamlanan TX geçmişinde en yeni 64 zaman damgalı satır, son 128 kaçışlı bayt, tutulan tüm geçmişi ASCII gösterimi veya HEX kopyalama. Reset/yeni imaj/geçersizleşmede terminal oturumu temizlenir. İşletim sistemi seri portu, otomatik toplu kuyruk veya fiziksel I/O yok.
- Üç IDE mantık regresyonu: ikili veri biçimleme, echo, hata enjeksiyonu, FIFO taşması ve reset. RustPIC 0.2.0-beta.19 değişmedi. Beta.2.23 main derleyici/AVR ve geliştirme Linux CI başarılı, diğer masaüstü sonuçları incelemede bekliyordu. Yeni aday bekliyor; manuel GUI/fiziksel kabul yok.

## 5.0.0-beta.2.23 [candidate]

- CEP-05F: F887 RX etkinleştirme, mutable byte değişkenine sınırlı alım ve açık CREN kurtarma. Ayrı durum: 0 timeout, 1 başarı, 2 framing/atılan bayt, 3 overrun, 4 geçersiz mod. Hatada eski hedef veri yok. TX ayarı ve statik PORTC sahipliği korunur.
- CEP-06B4: dört BRG ayarı, her ayarda üç gelen çerçeve, komut sınırı, FIFO, flag, overrun, CPU okuması ve kurtarma için bağımsız Python denetimi; CI JSON kanıtı. Dört HAL regresyonu, gözlem adaptörü ve echo örneği.
- RustPIC 0.2.0-beta.19. Beta.2.22 dört CI başarılı. Yeni aday bekliyor. Fiziksel yeterlilik, örneklenen RX hattı veya GUI terminal yok.

## 5.0.0-beta.2.22 [candidate]

- CEP-06B3: F887 asenkron sürekli 8 bit alıcı; host tarafından açık zamanlanan bayt/çerçeve hata durumu, on bit periyodu sonunda tamamlanma, iki bayt FIFO, RCIF, ilk bayta ait FERR, kalıcı OERR ve CREN/SPEN kurtarma. TXEN'den bağımsız, ortak baud register'ları.
- CPU RCREG okuması bir FIFO girdisi tüketir; debugger bellek/peek okumaları tüketmez. RCREG yazımı yok sayılır; RX flag'leri normalize edilir, reddedilen/kaybolan/iptal edilen çerçeve ve boş CPU okuma tanıları tutulur.
- Beş regresyon tanımı: dört baud yapılandırması, FIFO/flag/taşma, kurtarma/reset, host peek, TX bağımsızlığı ve üretilmiş ham SFR polling. RustPIC 0.2.0-beta.18. Beta.2.21 dört CI başarılı; yeni aday bekliyor. Elektriksel bit örnekleme, RX HAL, terminal veya fiziksel yeterlilik yok.

## 5.0.0-beta.2.21 [candidate]

- CEP-05E: dört F887 native polling TX HAL intrinsic'i, altı denetimli baud, dinamik byte, 1..255 polling sınırı, ayrı tampon kabulü/flush durumu ve stop. UART PORTC kaynağını alır; PWM/PORTC GPIO HAL çakışmaları reddedilir.
- CEP-06B2: sekiz BRG yapılandırması için bağımsız Python formül denetimi; iki kabul edilen çerçeve, reddedilen üçüncü yazım, 8N1 dalga biçimi, TXIF/TRMT ve çerçeve zamanları; planlanan 14.240 gözlem ve CI JSON.
- Beş HAL regresyonu, bir gözlem adaptörü, örnek ve ortak IDE kataloğu. RustPIC 0.2.0-beta.17. Beta.2.20 derleyici/AVR CI başarılı; masaüstü sürüyordu. Aday testleri bekleniyor; RX, elektriksel yönlendirme ve fiziksel yeterlilik yok.

## 5.0.0-beta.2.20 [candidate]

- CEP-06B1: sınırlı F887 asenkron normal polariteli 8N1 TX modeli, dört BRGH/BRG16 modu, TXREG kuyruğu ve kaydırma çerçevesi, komut sınırında salt okunur TXIF/TRMT. Ayrı sanal TX hattı ve başlangıç/bitiş çevrimli 1024 tamamlanmış bayt geçmişi.
- Dolu/desteklenmeyen yazma, ayar değişiminde iptal edilen bayt ve geçmiş kaybı için model tanıları. Reset durumu temizler. Fiziksel flag gecikmesi, çerçeveler arası boşluk, PORTC mux, RX veya otomatik UART kesmesi yok.
- Altı regresyon tanımı: yedi baud yapılandırması, dalga biçimi/kuyruk/taşma/iptal/flag ve üretilmiş polling firmware. RustPIC 0.2.0-beta.16. Beta.2.19 derleyici/AVR CI başarılı; masaüstü incelemede sürüyordu. Yeni aday bekliyor.

## 5.0.0-beta.2.19 [candidate]

- CEP-06A2: RS Simülasyon Stüdyosu F887 ADC sekmesi; dört isteğe bağlı giriş kodu, tümünü temizleme, canlı GO/ADIF/ayar/register yorumlama ve görünür takılmış/geçersiz durum. Fiziksel I/O yok; reset/yeni imaj girişleri temizler. Salt okunur sanal giriş erişimi eklendi.
- Bağımsız Python aritmetik denetimi, ham opcode düzeneklerinde 128 yapılandırma ve 7.552 komut sınırı örneği; tanımsız giriş, iki saat ve hizalama. CI ADC kanıt JSON'u üretir.
- İki inspector mantık regresyonu ve bir gözlem adaptörü testi. RustPIC 0.2.0-beta.15. Beta.2.18 derleyici/AVR CI başarılı, masaüstü incelemede sürüyordu. Yeni aday bekliyor; manuel GUI ve fiziksel kabul yok.

## 5.0.0-beta.2.18 [candidate]

- CEP-05D: F887 native sınırlı ADC polling HAL, üç intrinsic, literal AN0..3/Fosc bölücü 8 veya 32/1..255 polling bütçesi. Sağa hizalı sonuç, 32 NOP edinim beklemesi, açık 0/1 başarı; hatada GO/ADIF temizliği, meşgul/geçersiz durumda sıfır döndüren korumalı alt/üst bayt okuma.
- Derleyici bir geçici bank-zero slotu ve sayfa taşınabilir polling dalları kullanır; yeni çağrı yığını girişi yok. ADC kurulumu comparator ve ADIE kapatır; ADC/pin sahipliği ve ham SFR çakışmaları kullanıcı önkoşuludur.
- Altı regresyon tanımı: 56 dönüşüm, eski sonuç/süre aşımı/tekrar, kısa bütçe, sayfa ve scratch, geçersiz giriş ve birleşik örnek. Ortak IDE kataloğu; GUI analog giriş kontrolü henüz yok.
- RustPIC 0.2.0-beta.14. Beta.2.17 dört CI başarılı; yeni aday testleri bekleniyor. Genel u16, fiziksel edinim garantisi veya ADC kesmesi yok.

## 5.0.0-beta.2.17 [candidate]

- CEP-06A: sınırlı F887 ADC modeli; açık AN0–AN3 10 bit sanal giriş, Fosc/8 ve Fosc/32 dönüşüm süresi, GO tamamlanması, kalıcı ADIF, sağ/sol sonuç hizalama. Desteklenmeyen ayar veya tanımsız giriş tamamlanmaz. Reset girişleri ve bekleyen dönüşümü temizler.
- Beş regresyon tanımı; 112 dönüşüm kombinasyonu, sınır zamanlaması, geçersiz/tanımsız giriş, reset, iptal/tekrar ve harici referans. Üretilmiş firmware ham SFR erişimini kullanır.
- RustPIC 0.2.0-beta.13 adayı. Beta.2.16 derleyici, AVR ve Linux CI başarılı; incelemede Windows sürüyordu. ADC HAL, IDE giriş paneli, acquisition/elektriksel doğruluk, kesme tetikleme veya fiziksel yeterlilik yok. Yeni CI bekliyor.

## 5.0.0-beta.2.16 [candidate]

- CEP-05C: F887 PORTC/PORTD tam port GPIO yapılandırma/okuma/yazma; literal maske/ilk değer, örneklenen byte okuma, dinamik byte ifade ile latch yazımı. Önce giriş yönü, sonra latch ve nihai TRIS; PORT bit read-modify-write yok.
- Statik HAL ailesi kaynak denetimi çift PWM ile Timer2 HAL veya PORTC GPIO HAL kullanımını tüm derlenen fonksiyonlarda (kullanılmayan yardımcılar ve ayrı dallar dahil) reddeder. PORTD GPIO ve Timer0/1 birlikte kullanılabilir. Ham SFR ve çalışma zamanı sahipliği denetlenmez.
- Altı regresyon tanımı, GPIO/PWM örneği, ortak IDE HAL kataloğu ve belge. RustPIC 0.2.0-beta.12; incelemede beta.2.15 derleyici ve AVR CI başarılı, masaüstü sürüyordu. Yeni aday doğrulaması bekliyor; fiziksel yeterlilik yok.

## 5.0.0-beta.2.15 [candidate]

- CEP-05B: denetimli F887 çift PWM hazırlama/bağlama/durdurma intrinsic'leri; ortak dahili Timer2, bağımsız 10 bit duty kodları, PR2'ye bağlı literal sınırlar, CCP1 RC2 ve CCP2 RC1. Kurulumda pinler giriş; ilk periyot flag'ine göre 0/1 dönüşle çıkış bağlanır; durdurma önce pinleri ayırır.
- Ortak IDE HAL kataloğu ve örnek. 48 üretilmiş firmware/model yapılandırması dahil beş regresyon tanımı; ilk periyot kapısı, diğer pin yönleri, durdurma ve geçersiz çağrılar.
- RustPIC 0.2.0-beta.11. Beta.2.14 dört CI başarılı; yeni aday doğrulaması bekliyor. Kaynakların yalnız bu HAL'e ayrılması kullanıcı önkoşuludur, ham SFR çağrılarında zorlanmaz. Dinamik duty, ISR, 1024 duty kodu, elektriksel veya fiziksel yeterlilik yok.

## 5.0.0-beta.2.14 [candidate]

- CEP-05A: PIC16F887 için native, denetimli polling Timer HAL; dahili saat yapılandırma, 0/1 flag okuma, flag temizleme ve Timer1/2 durdurma için 11 intrinsic. Literal prescaler/preload/PR2/postscaler sınırları; diğer hedefler ve kesmeli firmware reddedilir. Mevcut normal lowering korunur.
- Ortak HAL imza kataloğu, hedefe göre IDE tamamlama ve sözdizimi renklendirme. Native polling örneği ve kesin opcode, 82 geçerli yapılandırma, geçersiz argüman, flag ve ifade entegrasyonu için altı regresyon tanımı.
- RustPIC 0.2.0-beta.10. Beta.2.13 main ve geliştirme dalında dört CI başarılı; yeni aday bekliyor. Fiziksel, interrupt HAL, genel u16 tipi veya elektriksel zamanlama iddiası yok.

## 5.0.0-beta.2.13 [candidate]

- CEP-04D: 13 dahili saatli Timer0/Timer1 yapılandırması için elle kodlanmış firmware ve gerçek simülatör gözlemleriyle bağımsız Python formül denetimi. Sayaç, taşma, kalıcı flag, yazım engeli, prescaler ve model çevrimleri; CI JSON kanıtı.
- Ayrışmış main ve geliştirme geçmişleri birleştirildi: main'deki 3D montaj rehberi, kamera ve beş ICSP bağlantı onayı; kapalı kontrol listesinde bağlam doğrulaması, güncel firmware-only ve programlayıcı güvenlik akışlarıyla birlikte korundu.
- Alpha.23 tarihsel kaydında iki dalın değişiklikleri yer alır. Fiziksel yeterlilik, imzalı sürüm veya otomatik yayın yok. Beta.2.12 dört CI başarılı; birleşik aday doğrulaması bekliyor.

## 5.0.0-beta.2.12 [candidate]

- CEP-04C2: F887 dahili saatli Timer0, OPTION_REG ile 1:2–1:256 veya prescaler bypass, kalıcı T0IF, banka eşlemeleri, reset ve yazımdan sonra iki çevrim engeli. Dört regresyon tanımı. Komut sınırı yaklaşımı; harici saat, watchdog ve Timer0 kesme tetikleme kapsam dışı.
- RustPIC 0.2.0-beta.9; beta.2.11 dört CI akışından geçti; yeni aday bekliyor.

## 5.0.0-beta.2.11 [candidate]

- CEP-04C1: F887 dahili saatli Timer1 komut çevrimi sayacı, 1/2/4/8 prescaler, 16 bit taşma ve kalıcı TMR1IF. Sayaç yazımı prescaler sıfırlar. Üç regresyon tanımı; harici saat/gate, Timer1 kesme tetikleme ve fiziksel zamanlama kapsam dışı. Timer0 ayrı adıma bırakıldı.
- Beta.2.10 düzeltmesi dört CI akışından geçti. RustPIC 0.2.0-beta.8 adayı; yeni CI bekleniyor.

## 5.0.0-beta.2.10 [candidate]

- CI düzeltmesi: uzun yapılandırmalarda gözlem firmware'i 8192 sözcük flash sınırını aşıyordu (9216 gözleme kadar). 256 sözcüklük NOP penceresi test düzeyinde PC yeniden konumlandırılarak kullanılır; çevrim ve çevre birimi durumu korunur. Matris küçültülmedi, çalışma zamanı ve imaj doğrulaması değiştirilmedi. İlk RustPIC/Linux/Windows CI başarısız; düzeltme CI bekliyor.

- CEP-04B: elle kodlanan firmware ile gerçek simülatör gözlemlerini bağımsız Python formülleriyle karşılaştıran Timer2/çift PWM denetimi; 48 yapılandırma, sayaç, kalıcı flag, kesirli duty, pin seviyeleri ve çevrim kontrolü. CI JSON kanıtı yükler. Çalışma zamanı değişmedi; fiziksel doğrulama yok. Beta.2.9 dört CI akışından geçti; yeni CI bekliyor.

## 5.0.0-beta.2.9 [candidate]

- CEP-04A: F887 simülatöründe RC1 CCP2 yanında RC2 tek çıkışlı CCP1 PWM; ortak Timer2 periyodu, bağımsız duty latch, yön ve temel steering denetimleri.
- Dört regresyon tanımı: bağımsız çıkışlar, periyot sınırında duty güncelleme, reset/mod denetimleri ve 64 prescaler/postscaler kombinasyonu. Yalnız komut sınırı modeli; enhanced PWM, shutdown, elektriksel zamanlama ve fiziksel doğrulama kapsam dışı.
- RustPIC 0.2.0-beta.7; önceki beta.2.8 kesin commit dört CI akışından geçti. Yeni aday CI bekliyor.

## 5.0.0-beta.2.8 [candidate]

- CEP-03C: PIC16F887 için isteğe bağlı native Timer2 yaprak ISR; #[interrupt(timer2)] ve enable_timer2_interrupt(), gerçek reset/kesme vektörleri, bağlam koruma, TMR2IF temizleme ve izole RAM. İlk flash sayfası 2048 sözcük sınırı, iç içe kesme yok.
- ISR yalnız byte yereller, sınırlı ifadeler/koşullar ve PORTD işlemlerini destekler; çağrı, bekleme, döngü ve diğer SFR'ler reddedilir. Ana program flag yazamaz; GIE otomatik açılmaz.
- F887 simülatöründe GIE/PEIE/TMR2IE/TMR2IF ile komut sınırında Timer2 kesme tetikleme. Giriş gecikmesi, başka kesme kaynakları veya fiziksel yeterlilik iddiası yoktur.
- Örnek, üç Rust regresyon tanımı ve bağımsız üretilmiş HEX denetimi (kullanıcı çağrısı dahil 64 planlanan kesme sınırı). Normal vektör testleri korunur; önceki izole ISR testi PORTD kuralına geçirildi, PORTC reddi eklendi.
- RustPIC 0.2.0-beta.6. Önceki beta.2.7 derleyici ve AVR CI başarılıydı; masaüstü CI sürüyordu. Aday testleri ve fiziksel kabul bekliyor.

## 5.0.0-beta.2.7 [candidate]

- CEP-03B: merkezi statik RAM politikası; normal düzen 80 değişken baytı, 13 scratch ve yedi kullanıcı çağrısını korur. Dahili F887 kesmeli ana program düzeni bağlam/ISR alanlarını ayırır; 64 değişken, on scratch, altı kullanıcı çağrısı ile delay/kesme yığın girişleri.
- İzole yaprak ISR lowering politikası sekiz özel scratch, bir özel geçici ve yedi yerel bayt kullanır; kullanıcı çağrısı, delay, döngü, aggregate ve indeksleme reddedilir. Bağlanmış ISR veya açık kullanıcı modu yoktur.
- Altı Rust regresyon tanımı: bellek bölümlendirme, kapasite, recursion/yığın, ana program yürütme/ayrılmış adresler, yaprak kısıtları ve mevcut vektör.
- RustPIC 0.2.0-beta.5 adayı. Beta.2.6 dört CI akışından geçti; yeni aday testleri bekliyor. Fiziksel veya otomatik kesme desteği iddiası yoktur.

## 5.0.0-beta.2.6 [candidate]

- CEP-03A: deneysel PIC16F887 yaprak ISR giriş/çıkış dizileri; W, STATUS ve PCLATH yalnız izole testlerde ayrılmış üç ortak RAM baytıyla korunur.
- Simülatörde açık kesme enjeksiyonu GIE, vektör/dönüş PC, durma, iç içe kesme ve sekiz girişli dönüş yığınını denetler; RETFIE etkin kesme durumunu kapatır ve GIE'yi açar. Otomatik çevre birimi kesmesi veya giriş zamanlaması yoktur.
- Beş Rust test tanımı ve bağımsız Python golden komut bağlam matrisi; model başına 512 durum kombinasyonu, ayrıca yığın/maskeleme/reset/negatif derleyici testleri. Bağımsız test CI'a eklendi.
- RustPIC kütüphanesi 0.2.0-beta.4 adayı. Native derleyici eski scratch yerleşimini ve trap vektörünü kullanır; ISR sözdizimi bilinçli olarak reddedilir. Fiziksel yeterlilik yoktur.
- Değişiklik öncesi beta.2.5 RustPIC CI (143 bağımsız ifade yürütmesi) ve AVR CI başarılıydı; masaüstü CI sürüyordu.

## 5.0.0-beta.2.5 [candidate]

- CEP-02: gerçek derleyici HEX çıktısını bağımsız Python PIC16 komut çözücüsünde çalıştıran deterministik ifade korpusu; bağımsız hesaplanan byte sonuçları ve PORTC yazma sırası.
- Planlanan 143 hedef/senaryo yürütmesi (15 ortak × 9 profil ve 8 sayfalı senaryo); dönüş yığını dengesi ve son döngü kontrolü; desteklenmeyen komutlar reddedilir. Elle kodlanmış golden komutlarla dört oracle öz testi.
- RustPIC CI oracle çalıştırır; beklenen/gözlenen yazmalar, HEX özeti, sözcük sayısı ve maksimum yığın derinliği JSON olarak saklanır. Rust simülatörü bağımlılığı yoktur.
- Değişiklik öncesi beta.2.4 RustPIC ve AVR CI başarılıydı; masaüstü CI sürüyordu. ISR/peripheral/fiziksel yeterlilik veya optimizer eklenmedi. Derleyici sürümü değişmedi.

## 5.0.0-beta.2.4 [candidate]

- RustPIC 0.2.0-beta.3 adayı: desteklenen iç içe byte ifade çağrılarında ortak scratch verileri argüman değerlendirmesinden önce çağıranın ayrı statik RAM alanına alınır, dönüşte W sonucu korunarak geri yüklenir. Recursion, derinlik ve RAM sınırları korunur.
- Dokuz profil, iç içe fonksiyon/koşul, değerlendirme sırası, RAM tükenmesi/recursion ve paged çağrı için beş derleyici/simülatör regresyon testi. CI bekliyor; bağımsız fiziksel doğrulama değildir.
- Dış inceleme ardından derleyici çekirdek programı ve ana yol haritası öncelik revizyonu eklendi; eski sayfa/simülatör belgeleri düzeltildi, kanıt matrisi güncellendi.
- ISR, tipli IR, u16, HAL ve genel peripheral simülasyonu plan aşamasındadır. Ticari/fiziksel kabul veya resmî RC yükseltmesi yok.

## 5.0.0-beta.2.3 [candidate]

- Hızlı düzeltme, derleyicinin konumunu bildirdiği en fazla sekiz kesin register harf düzeltmesini tek öneride işler; son kaynak seçili hedefte derlenmelidir. Değiştirilebilir değişken araması 32 adayla sınırlandı.
- Öneri etkin belge kimliğine, kaynak içeriğine ve hedefe bağlandı; geçersiz öneri iptal edilir, uygulama öncesi yeniden derlenir.
- Önizleme tüm kaynak yerine değişen satır aralığını, önce/sonra metnini, hedefi ve eklenen/çıkarılan satır sayısını gösterir. Dört regresyon testi eklendi.
- Otomatik register değiştirme, anlamsal doğruluk veya manuel arayüz kabulü iddiası yoktur. İncelemede beta.2.2 RustPIC, AVR ve Linux başarılıydı; Windows sürüyordu. Aday doğrulaması bekliyor.

## 5.0.0-beta.2.2 [candidate]

- Bağımsız çevrimdışı paket doğrulama komutu: güvenilir beklenen SHA-256, kesin aday commit/sürüm/platform ve dosya bazlı manifest bütünlüğü; arşiv üyeleri çıkarılmaz veya çalıştırılmaz.
- Sınırlı geçici arşiv kopyası aynı baytların özetlenip ayrıştırılmasını sağlar; yinelenen manifest anahtarları ve yaygın Windows dosya adı çakışmaları reddedilir.
- Beş regresyon testi, Windows/Linux CI'da test ve kesin paket doğrulaması eklendi. İki sürüm arşivi ve dağıtım belgesi güncellendi.
- Yayıncı imzası, yayın onayı, manuel kurulum veya fiziksel yeterlilik iddiası yoktur. İlk incelemede beta.2.1 masaüstü CI sürüyordu; bu bağımsız denetim IDE mantığını veya programlayıcı kilitlerini değiştirmez.

## 5.0.0-beta.2.1 [candidate]

- RC.1 hazırlığı: dokuz kapılı, kesin commit'e bağlı yayın kanıt defteri, bekleyen şablon ve katı şemalı çevrimdışı yapısal denetim komutu eklendi.
- Beş regresyon testi ve Linux CI çalıştırması eklendi; kanıt özgünlüğü veya yayın yetkisi otomatik kabul edilmez.
- Beta.2 commit'i dört CI akışından geçti. Manuel arayüz, fiziksel, kullanıcı, lisans ve ticari inceleme bekliyor. Geliştirme sürümü beta olarak kalıyor; resmî RC yükseltmesi yok.

## 5.0.0-beta.2 [candidate]

- Yardım, Başlangıç, Kontrol merkezi ve komut paletinden çift dilli Geri Bildirim ve Destek paneli; kullanılabilirlik ve derleyici/register dahil altı kategori.
- Sınırlı yerel rapor taslağı, isteğe bağlı cihaz hedefi, açık önizleme ve pano kopyalama. Düzenleme eski önizlemeyi geçersiz kılar; otomatik gönderim, telemetri, kaynak, yol veya log yoktur.
- İsteğe bağlı ilk derleme, rehberli deney, kullanım kolaylığı ve ödeme ilgisi anketi. Cevaplar ölçülmüş analitik, satın alma veya taahhüt değildir.
- Manuel GitHub sorun kaydı bağlantısı, pilot/sorun giderme protokolü ve iki geri bildirim doğrulama/gizlilik testi. Beta.1.1 çalışma alanı değişiklikleri dahildir.
- Gerçek kullanıcı pilotu, dış kabul, ödeme entegrasyonu veya imzalı installer henüz yoktur; aday CI ve manuel görsel kabul bekliyor.

## 5.0.0-beta.1.1 [candidate]

- Çalışma alanı tasarım düzenlemesi: nötr grafit Tunix paleti, sade köşeler, kompakt tipografi/boşluk ve çerçevesiz ikonlar; diğer temalar ve erişilebilirlik ayarları korundu.
- Cihaz/seri monitör üst menüde, proje ayarı/yenileme taşma menüsünde, mühendislik araçları katlanabilir grupta toplandı; kaynak ve kod taslağı daha sakin satırlara dönüştü.
- Sekme kapatma kalabalığı azaltıldı, başarılı kontrol bandı gizlendi, yol/durum metinleri tam açıklamalı kısaltıldı, editör alanı genişletildi, konsol kısaltıldı ve çıktı işlemleri menüye alındı; Görünüm panel seçenekleri eklendi.
- Başlangıç navigasyonu ve başlığı düzenlendi; Unicode yol görüntüleme testi eklendi. Özellik veya donanım güvenlik kilidi kaldırılmadı. Aday CI ve gerçek görsel kabul bekliyor; tüm diyaloglar yeniden tasarlanmadı.

## 5.0.0-beta.1 [candidate]

- Windows/Linux taşınabilir önizleme paketi: sabit arşiv metaverisi, dosya bazlı SHA-256 manifesti, kaynak commit'i, sürüm, platform ve arşiv özeti; CI arşivi yeniden açıp tüm girdileri doğrular.
- Çift dilli sürüm arşivi ve dosya yollarından arındırılmış çözülmüş Cargo bağımlılık envanteri, lockfile özetiyle paketlenir; tam SBOM veya lisans onayı değildir.
- Yeni launcher kurulumları eşleşen EXE manifesti gerektirir; manifestli önbellek EXE'leri seçim öncesi denetlenir. Özet biçimi ve yinelenen arşiv girdileri denetlenir. Eski önbellekler uyumlu fakat doğrulanmamıştır; yerel manifest yayıncı imzası değildir.
- Python paket ve Go launcher bütünlük testleri eklendi; IDE güncelleme denetleyicisi tam SHA-256 biçimini doğrular.
- İmzalı installer, imzalı sürüm, repoda sabitlenmiş lockfile, ticari yayın veya tekrarlanabilir EXE garantisi henüz yoktur. Aday CI ve manuel kabul bekliyor.

## 5.0.0-alpha.34 [candidate]

- İlk kullanım sayfası: dil/tema, çevrimdışı bellekte LED derleme, kısayollar ve proje/deney/teşhis bağlantıları; açılışta kurtarma önceliklidir.
- Editör boyutundan bağımsız kalıcı 12–22 pt arayüz yazı boyutu; ilk kullanımda yüksek kontrast tema seçilebilir.
- Ctrl+G / Düzenle menüsü / komut paletinden satır:sütun navigasyonu, giriş doğrulaması ve alpha.33.1 kaydırma düzeltmesi.
- Hedefe özel aranabilir derleyici SFR referansı: adres, bank ve kullanılamaz durumu; cihaz kataloğundaki yanıltıcı fiziksel yeterlilik etiketi düzeltildi.
- Navigasyon girdi regresyon testi ve çift dilli belge. Alpha.33.1 saha düzeltmeleri dahil; aday CI ve manuel arayüz/erişilebilirlik kabulü bekliyor.

## 5.0.0-alpha.33.1 [candidate]

- Saha hatası düzeltmesi: Microchip DS40001291H şekil 2-4–2-6 üzerinden CM1CON0/CM2CON0/CM2CON1, UART, pull-up ve PWM dahil 15 F88x register adı eklendi; eski hedefler ayrı tutuldu.
- Register hataları argümanın konumunu gösterir. Satıra git satır/sütun, Unicode uyumlu imleç ve açık kaydırma kullanır; eski imleç sonucu yeni konumu ezmez.
- Hızlı düzeltme tam derleme doğrulamasıyla register büyük/küçük harf düzeltmesi yapabilir; güvenli aday yoksa sessiz kalmak yerine açıklama gösterir. Otomatik çevre birimi değiştirme yoktur.
- Dokuz profil için register/bank regresyonu ve editör navigasyon/düzeltme testleri eklendi. RustPIC 0.2.0-beta.2. Önceki alpha.33 commit'i dört CI akışından geçti.
- Register eşleme, çevre birimi simülasyonu veya tam Rust desteği değildir. Bildirilen laboratuvarın tam kaynağı ve fiziksel testleri mevcut değil; aday doğrulaması bekliyor.

## 5.0.0-alpha.33 [candidate]

- Kaynak, proje manifesti ve native PIC HEX için sınırlı normal dosya okuma, aynı dizinde geçici dosyaya yazma/senkronizasyon eklendi. Yeni dosyalarda çakışmasız kayıt kullanılır.
- Normal kaynak kaydı, son kaydedilen içeriği geçici kayıt öncesi ve sonrasında denetler; harici değişiklik/silinme kaydı engeller, editör içeriği korunur. Başka dosyaya Farklı Kaydet kullanılabilir.
- Çökme kayıtları sınırlandırılıp doğrulandı; kurtarma, eski kaydı silmeden önce birleşik editör/kurtarma verisini yeni oturuma yazar. Aktif oturum, geçersiz oturum yolu ve bozuk kayıt reddedilir; açılış kurtarma hataları görünür.
- Kurtarılan boş dosyalar açık kayıt/vazgeçme işlemine kadar kaydedilmemiş olarak tutulur; sonraki otomatik kayıtlara dahil edilir.
- 13 regresyon testi tanımı (biri Unix'e özgü), çift dilli belge, geliştirme sürümü ve arşiv kayıtları eklendi. Alpha.32 değişiklik öncesi dört CI sürecinden geçti.
- Sınırlar: düşmanca dosya sistemi izolasyonu, süreçler arası tam işlem garantisi, elektrik kesintisinde kesin kalıcılık veya kaydedilmemiş deney/şema kurtarma yoktur. Donanım kilitleri değişmedi; aday CI ve manuel kabul bekliyor.

## 5.0.0-alpha.32 [candidate]

- PIC16F887 PDIP için çevrimdışı çift dilli Rehberli Deney Paketi: GPIO LED, buton, keypad, I2C LCD, sabit PWM ve UART TX.
- Altı deney kartı; amaç, malzeme, pin tablosu, ortak besleme/saat incelemesi, nominal sonuç, sınırlama ve görevler; mevcut eğitim merkezi korundu.
- Deney başına bellek içi taslak, bellekte RustPIC derleme, kaynak kopyalama, kullanıcı beyanı kontrol listesi ve JSON rapor eklendi; cihaz erişimi veya fiziksel yeterlilik yoktur.
- Üç mevcut örnek yeniden kullanıldı, üç düşük enerjili kaynak eklendi; kök ve masaüstü regresyon testleri altı örneği derler.
- Geliştirme sürümü, README, çift dilli arşiv ve belgeler güncellendi. İlk incelemede alpha.30/31 RustPIC ve AVR CI başarılıydı; masaüstü süreçleri bekliyordu.

## 5.0.0-alpha.31 [candidate]

- PIC Bench Studio dokuz native klasik PIC16 profiline genişletildi; cihaz seçici ve son derlemenin hedefini seçme eklendi.
- Profil başına bağımsız bellek içi taslak, yerel kayıt sayacı, flash/RAM/GPIO/konfigürasyon görünümü ve yalnızca eşleşen hedeften derleme kaydı eklendi.
- Kanıt şeması v2 seçilen hedefi ve derleyici profil bilgilerini içerir; otomatik fiziksel yeterlilik veya cihaz erişimi yoktur.
- Profil matrisi, hedef uyuşmazlığı ve taslak izolasyonu regresyon testleri eklendi; README, destek matrisi, teşhis merkezi ve deney kılavuzu güncellendi.
- Alpha.28 ve alpha.29 commit'leri dört CI akışından geçti; bu geliştirme sırasında alpha.30 masaüstü CI henüz sürüyordu. Fiziksel kanıt ve arayüz kabulü bekliyor.

## 5.0.0-alpha.30 [candidate]

- PIC16F887 için PIC Bench Studio eklendi: bellekteki HEX'in SHA-256 özeti ve derleme bilgileri, altı deney kategorisi, ortak düzenek, üç operatör tekrarı ve bağımsız doğrulama/kanıt kontrol listesi.
- Yerel JSON kanıtını dışa aktar veya kopyala; eksik/başarısız/engellendi/inceleme gerekli durumları açıkça belirtilir. Otomatik fiziksel yeterlilik yoktur. Programlama, cihaz keşfi, besleme veya ağ işlemi yapmaz.
- Tekrar verisi girilince düzenek kilitlenir; tarihsel derleme anlık kayıtları güncel derlemeden ayrılır. Açık sıfırlama, dışa aktarmada mevcut dosyanın üzerine yazmama.
- Beş bench kayıt regresyon testi, doğrudan sha2 bağımlılığı, çift dilli kılavuz ve dört arayüz erişim noktası eklendi.
- Geliştirme paketi sürümü, önizleme testinin benzersiz kimliği için alpha.30'a ilerletildi; kabul tamamlanana kadar aday durumu korunur. Resmî GitHub sürümü veya fiziksel yeterlilik yoktur.
- Önceki alpha.28 commit'i dört CI akışından geçti. Alpha.29 bu kayıt yazılırken RustPIC, AVR ve Linux'tan geçmişti; Windows bekliyordu.

## 5.0.0-alpha.29 [candidate]

- Başlangıç ekranı, Yardım, Kontrol merkezi ve komut paletinde çevrimdışı aranabilir sürüm arşivi; anlamsal sıralama, mevcut derleme göstergesi, önizleme/aday filtreleri ve kopyalama. Eski notlar korundu; kayıp sürümler uydurulmadı.
- Çift dilli arşiv tutarlılık ve sıralama testleri eklendi.
- Dokuz PIC profili için bağımsız HEX yapı ve tekrarlanabilirlik doğrulaması: hedef başına üç kaynak senaryosu, her vaka iki derleme, sabit konfigürasyon/vektör kontrolleri, SHA-256 manifesti ve 11 olumsuz derleme vakası.
- Python ayrıştırıcı öz testleri ve CI kanıt paketi eklendi; önceki bağımsız yürütme kontrolleri korundu.
- Kabul bekliyor; bu kayıt yayımlanmış sürüm veya fiziksel donanım yeterliliği değildir.

## 5.0.0-alpha.28 [candidate]

- Rust/AVR ve Windows IPECMD için salt okunur Ürün Teşhis Merkezi, kişisel verileri azaltılmış JSON raporu, çift dilli arayüz ve dört erişim noktası eklendi.
- Destek matrisi, bağımlılık/haklar ön envanteri, PIC bench kanıt şablonu ve altı test tanımı (platforma bağlı) eklendi.
- 67 güncellemeli TRS-RM-001 ana yol haritası yayımlandı; README başlangıç sürümü düzeltildi.
- Kabul bekliyor; fiziksel programlama yeterliliği iddiası yok.

## 5.0.0-alpha.27

Eski Windows IPECMD başlatma yolları düzeltildi: doğrulama sonrası EXE ve çalışma dizininden genişletilmiş yol öneki kaldırılır; 0xC0000005 açıkça teşhis edilir. Yerel yardım başarısızsa yalnızca aynı kurulumun IPECMD JAR ve paketlenmiş Java çalışma ortamı mevcutsa kullanılır; oturum boyunca seçilen altyapı sabitlenir, hedef yazma işlemi başka altyapıda tekrarlanmaz. Bildirilen çökme ve eksik Java için sahte CLI testleri eklendi; gerçek IPE 3.10 donanım testi yapılmadı.

## 5.0.0-alpha.26

PICkit 3 IPECMD uyumluluğu: MPLAB X IPE 3.10–6.19 için yetenek tabanlı eski sürüm akışı, eski kurulum yolları ve sürüm biçimleri, eğik çizgili yardım alternatifi, belgelenmiş W besleme anlamı, salt okunur kimlik alternatifi (OK/GF) ve eski OV yoksa açık ön/son kimlik kontrolü. Belirsiz besleme anlamı engellenir. Bağımsız PICkit 3 Programmer, IPECMD değildir. Eski sürüm yetenekleri sahte CLI testleriyle kapsanır; fiziksel doğrulama yapılmadı.

## 5.0.0-alpha.25

Açık geçersiz sıfır/bir cihaz kimliği bildirimi için tek oturumluk deneysel programlama onayı. Normal kimlik ve -OV denetimleri varsayılan kalır. Diğer elektrik, yanlış model ve araç hataları engeller. Açık yazma başarısı varsa bağımsız doğrulama denenir; doğrulanmamış kimlik başarılı oturum veya resetten çıkarma üretmez. Otomatik tekrar yok.

## 5.0.0-alpha.24

Yalnız firmware programlama artık besleme seçimini kısıtlamaz veya mod değişiminde seçilen beslemeyi sıfırlamaz. PICkit 3 ve harici besleme mevcut programlayıcı elektrik kontrollerini kullanır. Firmware hazır olma durumu besleme uygunluğundan ayrıdır; izole düşük akımlı hedef onayı, gerilim, ICSP, HEX ve bağımsız doğrulama korunur.

## 5.0.0-alpha.23

Tanımlı PIC16F887 devrelerinde programlayıcı içinde 3D ICSP bağlantı rehberi ve beş kullanıcı onayı eklendi. Şema ve oturum bağlamı değişince onaylar sıfırlanır. Montaj görünümünde adım adım hat listesi, pin üzerine gelince uç/hat açıklaması, tıklayarak hat vurgusu, tekerlekle yakınlaştırma ve sağ sürüklemeyle kamera dönüşü bulunur. Canlı pin renkleri simülatör kaynaklıdır; fiziksel bağlantı algılama ve tüm çevre birimlerinin davranış modeli bekleniyor.

Programlayıcı: oturuma özel açık yalnız firmware modu, doğrudan proje derleme düğmesi ve şema/ERC denetiminden bağımsız firmware derlemesi. Kayıtlı şemalar ve taslaklar korunur. Yalnız firmware modunda harici regüle besleme zorunludur; ölçülen gerilim, ICSP, HEX, cihaz kimliği ve bağımsız doğrulama kontrolleri korunur. Mod değişince önceki derleme ve onaylar geçersiz olur. Donanım denetimli yöntem kullanılabilir.

## 5.0.0-alpha.22

Güncelleme merkezi launcher ile aynı başarılı Windows geliştirme paketlerini izler. Süresi dolmuş paketler ve farklı dallar elenir; sürümler semantik olarak karşılaştırılır. Kanal değiştirildiğinde eski sonuç temizlenir. Launcher ile güncelleme adımları ve doğrudan paket bağlantısı gösterilir.

## 5.0.0-alpha.21

Sanal ölçüm araçları: iki kanallı dijital osiloskop, yükselen/düşen kenar tetikleme, sınırlı geçmiş, süre ağırlıklı duty ve ideal DC/RMS modeli, gözlenen periyot ve tam darbe genişlikleri, kenar/yön sayımı, pencere CSV ve iki sinyal görüntüleyicisinde duraklatılan kayıt sınırı. Fiziksel gerilim, akım, direnç, analog dalga veya çevrim altı zamanlama iddiası yoktur.

## 5.0.0-alpha.20

Sanal devre laboratuvarı: dijital hat probu, tek GPIO ve karşı beslemeye pull direnci olan buton, sanal giriş önceliği ve sıfırlama, Blink şablonu ve basit seri dirençli özel devrelerde lojik LED durumu. Desteklenmeyen hatlar bilinmez; desteklenen kapalı butonda çıkış çakışması belirtilir. Analog çözücü, gerçek gerilim/akım, kontak sıçraması, LCD/keypad modeli veya canlı Proteus bağlantısı yoktur.

## 5.0.0-alpha.19

Özel devre düzenleyicisi: 14 referans bileşen türü, ekleme/kaldırma/değer düzenleme, iki uçlu görsel hat atama ve ayırma, otomatik hat birleştirme engeli, bileşen CSV, proje kaydı ve montaj raporu. Yönetilen şablonlar korunur. Özel bileşen akımı bilinmez ve PICkit beslemesine uygun sayılmaz. Elektriksel çözücü veya yerel Proteus devre düzenleme yoktur.

## 5.0.0-alpha.18

Etkileşimli montaj çalışma alanı: izdüşümlü referans bileşenler, düzenlenebilir konum, kamera, hat vurgulama ve uç denetçisi; şemayla saklanan yerleşim. Simülatörde salt okunur derleme kopyası ve sanal MCU pin renkleri. Otomatik elektrik bağlantısı, PCB rotalama veya analog simülasyon yoktur.

## 5.0.0-alpha.17

Projeye özel Proteus bağlantısı, otomatik çalıştırma olmadan referansları açma, tıklanabilir pencere taraması, Windows uzun yol normalleştirme, kapalı köprüde işçi denetimi ve çevrimdışı ölçüm stüdyosu: sayısal CSV/TSV, tepe koruyan grafik, istatistik ve zaman imleçleri. Proteus dışa aktarım biçimleri yerel test gerektirir.

## 5.0.0-alpha.16

Deneysel Windows Proteus otomasyonu: PDS.exe ile proje açma, pencere tarama, doğrulanmış ön pencereye simülasyon komutu, bileşen alanlarını UI Automation ile tarama/yazma/geri okuma, açık kaydetme öncesi yedek. Yerel proje dosyası binary olarak değiştirilmez. Proteus sonuçları ve uyumluluk yerel test gerektirir.

## 5.0.0-alpha.15

Ortak Proteus Köprüsü: sınırlı SDF/PADS içe aktarma, açık HEX aktarımı, kayıtlı şema hat etiketi karşılaştırması, ERC ve CSV, 3D eşleme aktarımı. Başlangıç/proje kısayolları, donanım özeti ve pull-up önerileri. Proteus yerel devre düzenleme veya elektriksel ortak simülasyon yoktur.

## 5.0.0-alpha.14

Simülasyon Stüdyosu: sınırlı komut çevrimi GPIO kaydı, çok kanallı dijital sinyal görünümü, CSV, hız ayarı ve CPU/Flash denetimi. İzdüşümlü DIP görünümünde yakınlaştırma, döndürme ve pin yönü renkleri. Çevrimdışı kod eklentileri genişletildi. Analog veya tam çevre birimi simülasyonu değildir.

## 5.0.0-alpha.13

Mevcut 22 çift dilli ders ve iki uzun çift dilli kılavuz `docs/encyclopedia` altında toplandı. Ayrı Rust örnekleri, bölüm/sayfa indeksi, tüm kitaplarda arama, gömülü yedek, taşınabilir Markdown arşivi ve yeniden yükleme eklendi. Eski kılavuzlar arşiv olarak işaretlendi. İnternet gerekmez.

## 5.0.0-alpha.1

Windows launcher ile kurulan sürümlerde önceki paket diskteyse bu sayfadan ayrı bir pencerede açılabilir. Güncel launcher ayrıca çevrimdışı `--previous` seçeneğini destekler. PIC16F887 ve PIC16F877A için fiziksel kart kabulü bekleniyor.

## 4.0.0-beta.1

Yerel u8 dizilerine ve yapı alanlarına yazılabilir. Derleme sonrası RAM kullanımı görüntülenebilir. Başlangıç merkezi kesilen oturumdaki kaydedilmemiş taslakları geri açabilir. Linux x86_64 için paketleme eklendi.

Sabit u8 tablolarında 1–64 değer ve sınır denetimli indeksleme desteklenir.

Yardımcı fonksiyonlar en fazla üç değişmez u8 parametresi alabilir. Argümanlar soldan sağa değerlendirilir.

PIC16F887 için Deney 6 motor şablonu eklendi. Timer2 komut çevrimleriyle ilerliyor. CCP2 görev oranı periyot sınırında yükleniyor ve RC1 pinine yansıyor. Pinler panelinde darbe genişliği, görev oranı ve dalga görünümü var. Girişlerde basılı tutma veya tıklayarak seviye değiştirme seçilebilir.

Başlangıç merkezinden çevrimdışı sürüm geçmişi açılabilir. Pencere başlığı ve dağıtım paketinin adı IDE sürümünü izler. Motor ve programlayıcı için fiziksel kabul testleri bekleniyor.

## 3.0.0-rc.1

Arduino Uno ve klasik Nano projeleri, ayarlar ve güncelleme merkezi eklendi. Bu sürümün geliştirme paketlerinde Windows launcher, seri monitör, 3D PIC ve şema bağlantıları, dosya tabanlı ansiklopedi ve sekmeli simülatör kullanıma girdi.

## 2.0.0-rc.1

PIC komut simülatörü, PICkit programlama köprüsü ve çok sayfalı program desteği eklendi.

## 1.0.0-rc.1

Dokuz PIC16 hedef profili, çok dosyalı projeler, komut listesi ve hedefe göre tanı eklendi.

## 0.2.0

Türkçe ve İngilizce eğitim merkezi, komut paleti ve odak modu eklendi.

## 0.1.0

İlk masaüstü editörü ve Windows paketi.
