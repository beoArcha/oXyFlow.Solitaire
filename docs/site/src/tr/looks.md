# Kartlar, temalar ve ses

Bu sayfadaki her şey **Ayarlar**'da bulunur. **Popüler** sekmesi insanların en sık değiştirdiklerini toplar. Resimli
sekmelerde önizleme, seçiminizin nasıl göründüğünü gösterir.

Her değişiklik hemen geçerli olur ve hemen kaydedilir. Değiştirdiğiniz her ayarın yanında `•` işareti durur. Varsayılan değeri geri
getirmek için o satırda <kbd>Backspace</kbd> tuşuna basın veya işarete tıklayın. **Sistem** sekmesindeki **Tüm ayarları sıfırla** bunu
hepsi için yapar. Dil, az görme, favoriler, istatistikler, başarımlar ve kayıtlı oyun kalır.

## Kartlar

- **Dokuz yüz stili:** Uluslararası, Fransız, Alman, İtalyan, İspanyol, Portekiz, İsviçre, Macar ve Rus; her biri kendi
  takım işaretleriyle ya da valeler, kızlar ve papazlar üzerinde harflerle.
- **Beş arka stili:** Kafes, Karnaval, Süsleme, Kardan adamlar ve Aşk mektupları. **Arka rengi** ayrı bir seçimdir.
- **Yüz rengi:** temanın rengi, beyaz, fildişi, açık gri veya koyu.
- **Dört renkli deste:** siyah maça, kırmızı kupa, mavi karo ve yeşil sinek.
- **Kart boyutu:** `]` kartları büyütür, `[` küçültür ve `0` oyunun pencereye sığan boyutu seçmesini sağlar.
- **Masa:** rengi (temanın kendi rengi, yeşil çuha, mavi, kırmızı, gri, kahverengi veya siyah) ve dokusu (düz, çuha veya
  çizgili).

## Temalar

Bir tema, tüm oyun için bir renkler bütünüdür. On beş tane vardır: Koyu, Açık, Yüksek karşıtlık, Monokai, Dracula, Nord,
Gruvbox, Karlı Tatiller, Havai Fişek Gecesi, Tokyo Night, Miami Günü, Gündüz Rio, Gece Venedik, Gül Bahçesi ve Çikolata Kutusu. Hepsi [resimlerde](gallery.md#themes) yer alır.

Kendi temanızı da yapabilirsiniz: `theme.toml` adlı bir dosyayı [oyunun klasörüne](questions.md#files) koyun. Renkleri
yeterince okunaklıysa listede **Özel** olarak görünür.

## Kart yazı tipi {#card-font}

Oyun özel bir yazı tipine ihtiyaç duymaz. Daha ince kart resimleri isterseniz oyunun iki yazı tipi vardır:
**oXySol Mono**, yalnızca tek yazı tipi olan bir terminal için tam bir yazı tipi, ve **oXySol Symbols**, yalnızca kart
resimleri; zaten kullandığınız yazı tipinin arkasına konur.

1. **Yazı tiplerini kurun.** Oyunu kurduysanız bu zaten yapılmıştır. Kurulum olmadan kullanıyorsanız oyunun yanındaki
   `fonts` klasörünü açın ve `oXySolMono-Regular.ttf` ile `oXySolSymbols-Regular.ttf` dosyalarını kurun.
2. **Terminalinizin bunları kullanmasını sağlayın.** Klasik Windows konsolunda Ayarlar, Görünüm'de **oXySol yazı
   tipi** seçeneğini Açık yapın; bu, `oXySol Mono` kullanır. Başka her terminalde `oXySol Mono` yazı tipini tek font
   olarak seçin ya da kendi yazı tipinizi koruyup arkasına `oXySol Symbols` ekleyin.
3. **Ayarlar, Görünüm'de Simgeler için oXySol yazı tipini seçin.** Oyun birkaç kart işareti gösterir ve doğru görünüp görünmediklerini sorar.
   Hayır derseniz hiçbir şey değişmez.

## Ses ve müzik

**Ses** sekmesinde oyun müziği, menü müziği, kazanma müziği ve efektler için birer anahtar ve ses düzeyi, ayrıca
hepsini sınırlayan bir azami ses düzeyi vardır.

- **Ses stili:** Yumuşak veya Retro. Her sesin ve her müzik parçasının nasıl çalındığını değiştirir.
- **Müzik:** caz, pop, elektro, sakin, kış tatili ve karnaval. Son ikisi bir [sezona](#seasons) aittir ve siz onları
  açana kadar kapalıdır.
- **Kazanma kutlaması:** davul, trompet, kış tatili, karnaval veya rastgele bir seçim.
- **Çalar penceresi:** her parçayı baştan sona dinleyin, ileri veya geri sarın, hızını değiştirin ve
  ekolayzeri ayarlayın.

Linux'ta kurulum olmadan kullanılan sürümde veya uzak (SSH) bir bağlantı üzerinden oynarken ses yoktur.

## Sezonlar {#seasons}

Bir sezon oyunu birkaç haftalığına giydirir: tema, kart arkası, müzik ve kazanma kutlaması birlikte değişir. Her sezon,
siz açana kadar kapalıdır. Günleri başladığında ana menü size sorar. Ayarlar'daki Sezonlar sekmesinde onu istediğiniz
gün açıp kapatabilir ya da kendiliğinden başlayıp bitmesini sağlayabilirsiniz. Kapandığında kendi seçimleriniz geri
gelir.

- **Kış tatili**, 7 Aralık – 6 Ocak: kar, Noel şarkıları ve gece yarısı havai fişekleri.
- **Karnaval**, 28 Ocak – 10 Şubat: Rio de Janeiro'nun davulları ve Venedik'in maskeleri.
