# Sorular ve yanıtlar

## Kurulum, güncelleme ve kaldırma

### Oyunu nasıl kurarım, güncellerim veya kaldırırım?

[İndirme sayfasında](install.md) Windows, Mac ve Linux için adımlar vardır.

### Windows veya macOS dosya hakkında beni uyarıyor. Güvenli mi?

Uyarı, dosya imzalı olmadığı için çıkar: sertifika para ister, oyun ise ücretsizdir. Dosyanızın bizim yayımladığımız
dosya olduğundan emin olmak için [indirme sayfasındaki](install.md#good-to-know) sağlama toplamları listesiyle
karşılaştırın. Tüm [kaynak kodu](https://github.com/beoArcha/oXyFlow.Solitaire) herkese açıktır.

### Linux'ta neden ses yok?

Kurulum olmadan kullanılan sürümde ses yoktur. Bunun yerine `.deb` veya `.rpm` paketini kurun. Uzak (SSH) bir bağlantı
üzerinden de ses yoktur.

### Oyunun internete ihtiyacı var mı?

Hayır. Hiçbir şeye bağlanmaz; reklam ve hesap da yoktur.

## Pencere

### “Terminal çok küçük” yazıyor

Oyun 100 sütun ve 30 satır ister. Pencereyi büyütün ya da metni <kbd>Ctrl</kbd>+<kbd>-</kbd> ile küçültün (Mac'te
<kbd>Command</kbd>+<kbd>-</kbd>).

### Kart işaretleri yerine kare veya soru işareti görüyorum

Yazı tipinizde bu işaretler yok. Ayarlar, Görünüm'de **Simgeler** seçeneğini **ASCII** yapın ya da oyunu `oxysol --ascii`
ile başlatın. Oyun yalnızca düz harfleri ve işaretleri kullanır.

### Renkler yanlış görünüyor

Ayarlar, Görünüm'de **Renk derinliği** seçeneğini 256 veya 16 renk yapın. Oyun 16 renkle de çalışır. Hiç renk olmayan bir
terminalde denemedik.

### Dili nasıl değiştiririm?

Ana menünün sol üst köşesindeki bayrağa tıklayın ya da Ayarlar'ı kullanın. Dil hemen değişir.

## Eller {#deals}

### Aynı eli nasıl yeniden oynarım veya birine gönderirim?

Her elin bir numarası vardır: **tohum**. Oyun sırasında kopyalamak için `c` tuşuna basın. Karşınızdaki kişi ana menüde
**Tohumdan yeni oyun** seçeneğini seçer, aynı oyunu seçer ve numarayı yazar. Böylece kartlar her bilgisayarda aynı olur.
Ayarlar'da kuralları değiştirdiyseniz o da kuralları aynı şekilde değiştirmelidir.

Eski ellerinizden birini yeniden oynamak için **Tohumdan yeni oyun** ve ardından **Oynanan tohumlar** seçeneğini seçin ya
da onu İstatistikler'de bulun.

### “Kazanılabilir” ne demek?

Oyun, eli hamle hamle kazanmanın bir yolunu bulmuştur. Kapalı olanlar dahil her kartı bilir, bu yüzden kazanılabilir bir
el, onları görmeyen bir oyuncu için yine de zor olabilir.

### Yalnızca kazanılabilir eller nasıl gelir?

Oyunlar listesinde `w` tuşuna basın ya da Ayarlar, Kurallar'da **Yalnızca kazanılabilir eller** seçeneğini açın. Oyun
sırasında `w`, bu elin baştan kazanılabilir olup olmadığını ve şu anda hâlâ kazanıp kazanamayacağınızı söyler.

### Neden bazen “karar verilemedi” yazıyor?

Bazı eller makul bir sürede denetlenemeyecek kadar zordur. “Karar verilemedi”, yanıtın bilinmediği anlamına gelir,
elin kaybedildiği anlamına gelmez. La Belle Lucie'de böyle bir denetim hiç yoktur.

### İpuçları hile yapar mı?

İzin vermediğiniz sürece hayır. Bir ipucu (`h`) yalnızca görebildiklerinizi bilir. Ayarlar, Oynanış'taki **İpuçları neyi kullanır**
her kartı ya da yalnızca kuralları bilmesini sağlar. `b` tuşu kazandıran bir hamle gösterir ve her zaman kapalı kartlara
bakar.

## Verileriniz

### Oyunlarım ve ayarlarım nerede? {#files}

Bilgisayarınızda tek bir klasörde:

- **Windows:** `%APPDATA%\oXyFlow\oXySol\data`
- **Mac:** `~/Library/Application Support/oXyFlow.oXySol`
- **Linux:** `~/.local/share/oxysol`
- **Kurulum olmadan, her sistemde:** oyunun yanındaki `data` klasörü

### Oyunlarımı başka bir bilgisayara nasıl taşırım?

Her iki bilgisayarda da oyunu kapatın, sonra tüm klasörü kopyalayın.

### İstatistiklerimi nasıl silerim?

Ayarlar, Sistem'de **Geçmişi ve istatistikleri sil** seçeneğini seçin. Bitirmediğiniz oyun korunur.
