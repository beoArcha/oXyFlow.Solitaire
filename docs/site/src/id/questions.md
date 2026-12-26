# Pertanyaan

## Memasang, memperbarui dan menghapus

### Bagaimana saya memasang, memperbarui atau menghapus permainan?

Di [halaman unduhan](install.md) ada langkah-langkah untuk Windows, Mac dan Linux.

### Windows atau macOS memperingatkan saya tentang berkas ini. Apakah aman?

Peringatan muncul karena berkas tidak ditandatangani: sertifikat itu berbayar, sedangkan permainannya gratis. Untuk
memastikan bahwa berkas Anda adalah yang kami terbitkan, bandingkan dengan daftar checksum di [halaman
unduhan](install.md#good-to-know). Seluruh
[kode sumber](https://github.com/beoArcha/oXyFlow.Solitaire) bersifat publik.

### Mengapa tidak ada suara di Linux?

Versi tanpa instalasi tidak bersuara. Pasanglah paket `.deb` atau `.rpm`. Suara juga tidak ada melalui koneksi jarak jauh
(SSH).

### Apakah permainan membutuhkan internet?

Tidak. Permainan tidak pernah terhubung ke mana pun, dan tidak ada iklan maupun akun.

## Jendela

### Muncul “Terminal terlalu kecil”

Permainan membutuhkan 100 kolom dan 30 baris. Perbesar jendela, atau perkecil teks dengan <kbd>Ctrl</kbd>+<kbd>-</kbd> (di
Mac <kbd>Command</kbd>+<kbd>-</kbd>).

### Saya melihat kotak atau tanda tanya bukan tanda kartu

Font Anda tidak memiliki tanda ini. Di Pengaturan, Tampilan, setel **Simbol** ke **ASCII**, atau jalankan permainan
dengan `oxysol --ascii`. Permainan lalu hanya memakai huruf dan tanda biasa.

### Warna tampak salah

Di Pengaturan, Tampilan, setel **Kedalaman warna** ke 256 atau 16 warna. Permainan juga bekerja dengan 16 warna. Kami belum
mengujinya di terminal tanpa warna sama sekali.

### Bagaimana saya mengubah bahasa?

Klik bendera di sudut kiri atas menu utama, atau gunakan Pengaturan. Bahasa berubah seketika.

## Pembagian {#deals}

### Bagaimana saya memainkan pembagian yang sama lagi, atau mengirimkannya ke orang lain?

Setiap pembagian memiliki nomor, **seed**. Tekan `c` selama permainan untuk menyalinnya. Orang itu memilih **Permainan
baru dari seed** di
menu utama, memilih permainan yang sama dan mengetik nomornya. Dengan begitu kartunya sama di setiap komputer. Jika
Anda telah mengubah
aturan di Pengaturan, orang itu harus mengubahnya dengan cara yang sama.

Untuk memainkan salah satu pembagian lama Anda lagi, pilih **Permainan baru dari seed** lalu **Seed yang pernah
dimainkan**, atau temukan di Statistik.

### Apa arti “bisa dimenangkan”?

Permainan telah menemukan cara untuk memenangkan pembagian, langkah demi langkah. Permainan tahu setiap kartu,
termasuk yang tertutup, jadi pembagian yang bisa
dimenangkan tetap bisa sulit bagi pemain yang tidak melihatnya.

### Bagaimana saya mendapatkan hanya pembagian yang bisa dimenangkan?

Tekan `w` di daftar permainan, atau nyalakan **Hanya bisa dimenangkan** di Pengaturan, Aturan. Selama permainan,
`w` memberi tahu apakah pembagian ini bisa dimenangkan dari awal, dan apakah Anda masih bisa menang sekarang.

### Mengapa kadang muncul “belum pasti”?

Beberapa pembagian terlalu sulit untuk diperiksa dalam waktu wajar. “Belum pasti” berarti jawabannya belum diketahui,
bukan bahwa pembagian itu kalah. Untuk La Belle Lucie pemeriksaan ini tidak ada.

### Apakah petunjuk curang?

Tidak, kecuali Anda mengizinkannya. Petunjuk (`h`) hanya tahu apa yang bisa Anda lihat. **Petunjuk boleh memakai** di
Pengaturan, Permainan membiarkannya tahu
setiap kartu, atau hanya aturan. Tombol `b` menunjukkan langkah menang dan selalu melihat kartu tertutup.

## Data Anda

### Di mana permainan dan pengaturan saya? {#files}

Dalam satu folder di komputer Anda:

- **Windows:** `%APPDATA%\oXyFlow\oXySol\data`
- **Mac:** `~/Library/Application Support/oXyFlow.oXySol`
- **Linux:** `~/.local/share/oxysol`
- **Tanpa instalasi, di setiap sistem:** folder `data` di samping permainan

### Bagaimana saya memindahkan permainan saya ke komputer lain?

Tutup permainan di kedua komputer, lalu salin seluruh folder.

### Bagaimana saya menghapus statistik saya?

Pilih **Hapus riwayat dan statistik** di Pengaturan, Sistem. Permainan yang belum selesai tetap tersimpan.
