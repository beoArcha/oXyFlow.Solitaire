# Kartu, tema dan suara

Semua di halaman ini ada di **Pengaturan**. Tab **Populer** mengumpulkan apa yang paling sering diubah orang. Di tab dengan
gambar, pratinjau menunjukkan tampilan pilihan Anda.

Setiap perubahan langsung berlaku dan langsung disimpan. Tanda `•` muncul di samping setiap pengaturan yang Anda ubah. Untuk
mengembalikan nilai bawaannya, tekan <kbd>Backspace</kbd> di baris itu atau klik tandanya. **Atur ulang semua pengaturan** di tab
**Sistem** melakukannya untuk semuanya. Bahasa, penglihatan rendah, favorit, statistik, prestasi, dan permainan tersimpan tetap.

## Kartu

- **Sembilan gaya muka:** Internasional, Prancis, Jerman, Italia, Spanyol, Portugis, Swiss, Hungaria dan Rusia, masing-masing
  dengan tanda jenis atau huruf sendiri di jack, ratu dan raja.
- **Lima gaya punggung:** Kisi, Karnaval, Ornamen, Manusia salju dan Surat cinta. **Warna punggung** adalah pilihan terpisah.
- **Warna muka:** warna tema, putih, gading, abu muda atau gelap.
- **Dek empat warna:** sekop hitam, hati merah, wajik biru dan keriting hijau.
- **Ukuran kartu:** `]` membuat kartu lebih besar, `[` membuatnya lebih kecil dan `0` membiarkan permainan memilih
  ukuran yang muat di jendela.
- **Meja:** warnanya (milik tema, beludru hijau, biru, merah, abu-abu, cokelat atau hitam) dan teksturnya (polos,
  beludru atau bergaris).

## Tema

Tema adalah kumpulan warna untuk seluruh permainan. Ada lima belas: Gelap, Terang, Kontras tinggi, Monokai, Dracula, Nord,
Gruvbox, Liburan Bersalju, Malam Kembang Api, Tokyo Night, Siang Miami, Rio Siang, Venesia Malam, Taman Mawar dan Kotak Cokelat. Semuanya ada di
[gambar](gallery.md#themes).

Anda juga bisa membuat sendiri: taruh sebuah berkas bernama `theme.toml` ke dalam
[folder permainan](questions.md#files). Tema itu lalu muncul di daftar sebagai **Kustom**, jika warnanya cukup mudah dibaca.

## Font kartu {#card-font}

Permainan tidak membutuhkan font khusus. Jika Anda ingin gambar kartu lebih halus, permainan ini membawa dua font:
**oXySol Mono**, font utuh untuk terminal yang hanya punya satu font, dan **oXySol Symbols**, hanya gambar kartu,
untuk ditaruh di belakang font yang sudah Anda punya.

1. **Pasang kedua font.** Jika Anda memasang permainan, fontnya sudah terpasang. Jika Anda memakainya tanpa instalasi,
   buka folder `fonts` di samping permainan dan pasang berkas `oXySolMono-Regular.ttf` dan `oXySolSymbols-Regular.ttf`.
2. **Pilih di terminal Anda.** Di konsol Windows klasik, setel **Font oXySol** ke Aktif di Pengaturan, Tampilan;
   konsol memakai `oXySol Mono`. Di terminal lain, pilih `oXySol Mono` sebagai font utuh, atau pertahankan font Anda
   dan taruh `oXySol Symbols` di belakangnya.
3. **Setel Simbol ke Font oXySol** di Pengaturan, Tampilan. Permainan menunjukkan beberapa tanda kartu dan bertanya apakah tampak
   benar. Jika Anda menjawab Tidak, tidak ada yang berubah.

## Suara dan musik

Tab **Suara** memiliki sakelar dan volume untuk musik permainan, musik menu, musik kemenangan dan efek, serta
volume maksimum yang membatasi semuanya.

- **Gaya suara:** Lembut atau Retro. Pilihan ini mengubah bunyi setiap suara dan setiap lagu.
- **Musik:** jazz, pop, electro, tenang, liburan musim dingin dan karnaval. Dua yang terakhir termasuk dalam sebuah
  [musim](#seasons) dan mati sampai Anda menyalakannya.
- **Perayaan kemenangan:** tabuhan drum, terompet, liburan musim dingin, karnaval atau pilihan acak.
- **Jendela pemutar:** dengarkan setiap lagu secara utuh, maju atau mundur, ubah kecepatannya dan atur ekualisernya.

Tidak ada suara di versi Linux tanpa instalasi, atau saat Anda bermain melalui koneksi jarak jauh (SSH).

## Musim {#seasons}

Sebuah musim menghias permainan selama beberapa minggu: tema, punggung kartu, musik dan perayaan kemenangan berubah
bersama. Setiap musim mati sampai Anda menyalakannya. Saat hari-harinya dimulai, menu utama bertanya kepada Anda. Di
Pengaturan, Musim, Anda bisa menyalakan dan mematikannya kapan saja, atau membiarkannya mulai dan berakhir sendiri. Saat
musim itu mati, pilihan Anda sendiri kembali.

- **Liburan musim dingin**, 7 Desember – 6 Januari: salju, lagu Natal dan kembang api tengah malam.
- **Karnaval**, 28 Januari – 10 Februari: genderang Rio de Janeiro dan topeng Venesia.
