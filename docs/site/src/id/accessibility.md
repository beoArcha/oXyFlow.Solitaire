# Aksesibilitas

Setiap aksi bekerja dengan papan ketik dan hampir semuanya juga dengan tetikus, dan warna tidak pernah menjadi
satu-satunya penanda. Halaman ini menjelaskan apa yang membantu, di mana menemukannya, dan apa yang tidak bisa dilakukan
permainan.

## Penglihatan rendah

**Penglihatan rendah** adalah satu sakelar. Permainan menawarkannya saat pertama kali dijalankan, dan selalu ada di
Pengaturan, pada tab Populer dan Tampilan. Sakelar ini mengatur:

- tema **Kontras tinggi**, dengan kontras minimal 7:1 untuk semua teks dalam tema apa pun yang Anda pilih nanti,
- kartu terbesar yang muat di jendela, dengan tingkat dan jenis tebal,
- cahaya tebal dan tanda lebih besar untuk kartu yang dipilih dan targetnya,
- teks lebih besar, di konsol Windows klasik. Di terminal lain gunakan zum mereka sendiri, biasanya
  <kbd>Ctrl</kbd>+<kbd>+</kbd>
  (di Mac <kbd>Command</kbd>+<kbd>+</kbd>).

Anda masih bisa mengubah masing-masing. Saat Anda mematikan sakelar, pengaturan Anda sebelumnya kembali.

## Penglihatan warna

- **Penglihatan warna** di Pengaturan, Tampilan memiliki mode untuk protanopia, deuteranopia, tritanopia dan monokrom.
  Mode ini mengganti warna yang membawa makna dengan warna yang mudah dibedakan.
- **Dek empat warna** memberi setiap jenis warna sendiri.

## Tanda dan kata di samping warna

- Jenis adalah tanda (♠ ♥ ♦ ♣) di samping tingkat.
- Item terpilih memiliki tanda (`►`), begitu juga kartu yang diambil dan tempat yang bisa ditujunya.
- Jawaban untuk “Bisakah dimenangkan?” juga memiliki tanda: `√` ya, `×` tidak, `?` belum pasti.
- Dua baris di bawah papan mengatakan dengan kata-kata apa yang terjadi. `Sekarang:` menyebut kartu di bawah kursor, misalnya
  `Sekarang: Kolom 1: empat wajik`. `Lakukan:` mendaftar tombol yang melakukan sesuatu pada saat ini.

## Papan ketik dan tetikus

- `?` atau <kbd>F1</kbd> membuka daftar semua tombol. Mereka juga ada di halaman [Kendali](controls.md).
- `v` mendaftar setiap aksi, mengatakan mana yang bekerja sekarang dan mengapa yang lain tidak.
- Dengan tetikus, klik sebuah kartu lalu targetnya, atau seret. Klik dua kali mengirimnya ke tempat terbaik.
- Anda tidak perlu terburu-buru. Jam hanya menghitung waktu, dan `u` mengurungkan satu langkah.

## Gerakan berkurang

**Gerakan berkurang** di Pengaturan, Tampilan menghentikan animasi. **Selesai otomatis** tetap memainkan langkah terakhir
permainan yang sudah menang satu per satu. Tombol apa pun menghentikannya, dan Anda bisa mematikannya di Pengaturan,
Permainan.

## Apa yang tidak bisa dilakukannya

- **Pembaca layar:** kami belum menguji permainan dengan pembaca layar apa pun, jadi kami tidak bisa menjanjikan bahwa
  permainan ini bekerja dengannya. Baris `Sekarang:` dan `Lakukan:` adalah teks polos, tetapi papan adalah gambar yang
  terbuat dari karakter.
- **Ucapan dan braille:** permainan tidak memiliki dukungan sendiri.
- **Tombol Anda sendiri:** tombol tidak bisa diubah.
- **Jendela kecil:** permainan membutuhkan 100 kolom dan 30 baris. Teks yang sangat besar mungkin tidak menyisakan cukup
  ruang. Di jendela yang lebih kecil, tekan `q` untuk keluar.
- **Tingkat suara apa pun dengan tetikus:** penggeser bergerak dalam langkah 5%. Untuk tingkat di antaranya, ketik
  angkanya di Pengaturan, Suara.
- **Kontras penuh dalam 16 warna:** pada kartu berwarna terang, hanya jenis kartu hitam yang punya kontras penuh, juga
  dengan Penglihatan rendah. Yang lain paling lemah dengan warna muka Abu muda. Permainan memeriksa warna RGB tema Anda
  sendiri, bukan 16 warna bernama.

Jika sesuatu membuat Anda tidak bisa bermain, silakan [beri tahu kami](https://github.com/beoArcha/oXyFlow.Solitaire/issues).
