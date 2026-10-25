# Luma — UI & Motion Design Guide

Panduan untuk membuat aplikasi lain dengan bahasa visual dan gerakan yang serupa dengan Luma.
Referensi: implementasi Luma 1.16.0. Dokumen ini bisa disalin ke repository aplikasi baru.

## 1. Arah desain

**Permukaan gelap yang menyatu, informasi ringkas, kontrol yang proporsional, dan gerakan yang terasa ringan.**

Antarmuka memberi ruang pada pekerjaan pengguna. Informasi muncul saat diperlukan, tindakan mudah dijangkau, dan animasi menjelaskan perubahan keadaan.

Karakter utamanya:

- Latar hitam pekat dengan teks putih dan abu-abu yang tenang.
- Mint sebagai aksen utama; warna lain memiliki fungsi yang jelas.
- Sedikit kartu. Kelompokkan isi melalui jarak, alignment, dan pemisah tipis.
- Sudut lembut, tombol sederhana, ikon vektor yang mudah dibaca.
- Transisi berasal dari posisi dan ukuran elemen yang sedang terlihat.
- Bounce kecil pada perubahan wadah; hover membesar sedikit.
- Kepribadian hadir lewat respons singkat, tanpa memenuhi layar dengan dekorasi.

Untuk aplikasi lain, pertahankan prinsip tersebut. Bentuk notch, posisi di atas layar, fitur musik, dan maskot adalah pilihan sesuai kebutuhan produk.

## 2. Cara membaca angka

Semua ukuran memakai **logical pixel**, sebelum skala DPI diterapkan.

- **Referensi Luma**: ukuran dan perilaku yang ada di aplikasi saat ini.
- **Adaptasi aplikasi baru**: pedoman untuk membawa gayanya ke bentuk atau platform lain.

Ukuran panel Luma merupakan referensi proporsi. Aplikasi editor, dashboard, atau aplikasi mobile tetap memakai luas kerja yang sesuai dengan isinya.

## 3. Warna

| Token | Nilai | Penggunaan |
| --- | --- | --- |
| `surface.base` | `#000000` | Permukaan utama |
| `surface.control` | `#24252A` | Tombol sekunder dan kontrol lokal |
| `surface.play` | `#24282A` | Lingkaran play/pause |
| `surface.field` | `#1C2633` | Latar kolom editor kompak |
| `border.subtle` | `#222B38` | Garis pemisah dan batas kontrol |
| `text.primary` | `#FFFFFF` | Judul, nilai utama, tindakan |
| `text.secondary` | `#85858E` | Deskripsi, metadata, bantuan |
| `accent.primary` | `#7DEBD5` | Mint: pilihan aktif, progres, fokus |
| `accent.soft` | `#C7FFF2` | Mata, detail ekspresi, knob aktif |
| `accent.info` | `#69CAFF` | Air minum dan informasi terkait |
| `accent.focus` | `#BAA9FF` | Timer fokus |
| `accent.danger` | `#FF5265` | Error, peringatan, rekaman |
| `action.primary` | `#245C4B` | Tombol Save pada pengaturan |
| `selection` | `#315F57` | Seleksi teks |
| `toggle.on` | `#357E6B` | Track sakelar aktif |
| `toggle.off` | `#303239` | Track sakelar nonaktif |

Aturan penggunaan:

- Dominasi permukaan hitam. Gunakan aksen pada bagian yang perlu dibaca atau dioperasikan.
- Dalam satu kelompok, utamakan satu warna aksen.
- Tombol utama cukup memakai fill hijau gelap dan teks terang.
- Error selalu disertai keterangan; status aktif juga memiliki bentuk atau label.
- Pertahankan warna semantik yang sama di semua halaman.

Hindari gradient dekoratif, glow neon, blur tebal, banyak warna aksen sekaligus, dan border berlapis pada setiap kelompok.

Tema kustom mempertahankan permukaan hitam dan warna semantik. Ubah token aksen utama, warna mata, seleksi dan shade tombol/sakelar sebagai satu keluarga. Pilihan Appearance menempatkan preview dua mata vektor yang bergerak di kiri, swatch dan HEX di kanan; semua tetap satu permukaan tanpa kartu tambahan. Preview langsung memakai draft, Save menyimpan dan Close/Esc mengembalikan warna sebelumnya. Animasi preview memakai gerak idle dan hanya meminta frame selama panel terlihat.

## 4. Tipografi

Referensi Luma memakai **Segoe UI**, dengan regular dan bold. Ukuran renderer adalah logical pixel.

| Peran | Referensi Luma | Adaptasi aplikasi baru |
| --- | --- | --- |
| Judul panel besar | 17 px, bold | 17–20 px |
| Judul konten/notifikasi | 14–15 px, bold | 14–16 px |
| Nama aplikasi di header | 13 px, bold | 13–15 px |
| Isi dan kontrol | 11–13 px | 12–14 px untuk aplikasi desktop biasa |
| Metadata | 9–10.5 px | 11–12 px jika ruang memungkinkan |
| Informasi tambahan sangat kompak | 8–8.5 px | Batasi untuk informasi yang tidak kritis |
| Angka utama/timer | 21–28 px atau sesuai peran | Sesuaikan dengan hierarki informasi |
| Jam pada notch tertutup | 14 px, bold | Gunakan angka dengan lebar stabil bila tersedia |

Jaga hierarki melalui ukuran, berat, warna, dan jarak. Hindari judul sangat besar pada panel kecil, paragraf bantuan panjang, atau semua label memakai uppercase.

Pada platform lain, gunakan sans-serif sistem dengan proporsi serupa. Ukur ulang teks setelah mengganti font. Untuk layout HTML, line-height awal 1.4–1.6 dapat dipakai lalu disesuaikan dengan metrik font.

## 5. Layout dan bentuk

### Satu permukaan utama

Susun halaman sebagai satu bidang yang berkesinambungan:

1. Header ringkas untuk identitas, konteks, dan status penting.
2. Area isi dengan alignment yang konsisten.
3. Area tindakan dan navigasi yang tidak berebut ruang dengan isi.

Gunakan daftar, baris, kolom, garis progres, dan pemisah tipis. Beri latar lokal pada elemen yang memang dapat dioperasikan, seperti input atau tombol.

### Jarak

Skala awal untuk aplikasi baru: **4, 8, 12, 16, 24, 32 px**.

| Kebutuhan | Pedoman |
| --- | --- |
| Ikon ke label | 6–8 px |
| Antarkontrol yang berkaitan | 8–12 px |
| Antarkelompok | 16–24 px |
| Padding panel biasa | 20–24 px |
| Padding panel sangat kompak | 12–16 px |
| Pemisah | 1 px dengan warna redup |

Di Luma, halaman reguler menyisakan ruang sekitar 36 px di sisi isi untuk navigasi samping. Settings memakai inset sekitar 24 px.

### Radius dan outline

- Tombol berlabel: bentuk pill, radius setengah tinggi.
- Input kompak: radius sekitar 8–10 px, atau underline tipis seperti editor Water.
- Artwork: sudut sekitar 8–10 px.
- Panel mengambang pada aplikasi baru: mulai dari radius 16–24 px.
- Outline lokal: sekitar 1 px; ikon garis umumnya 1.2–1.8 px.
- Permukaan hitam Luma tidak membutuhkan shadow besar atau outline luar yang dominan.

Notch Luma memiliki bahu lengkung yang menyatu dengan tepi atas layar dan sudut bawah membulat. Pada panel yang mengambang bebas, rounded rectangle sederhana lebih sesuai.

### Ukuran wadah referensi

| Keadaan Luma | Lebar × tinggi |
| --- | --- |
| Tertutup | 150 × 30 px |
| Minimal/browser | 112 × 5 px |
| Halaman reguler | 420 × 164 px |
| Notifikasi | 360 × 60 px |
| Lirik | 520 × 164 px |
| Launcher | 560 × 272 px |
| Daily Overview | 560 × 272 px |
| Per-app Mixer | 520 × 248 px |
| Widgets & Marketplace | 560 × 276 px |
| Settings | 600 × 286 px |

Surface yang sama dapat berubah ukuran mengikuti tugas. Pada aplikasi besar, terapkan pola ini pada panel atau area kerja yang relevan.

## 6. Komponen

### Header

- Identitas cukup berupa nama aplikasi. Luma memakai teks **Luma** di kiri atas.
- Pertahankan status penting selama wadah berubah ukuran.
- Interpolasikan posisi dan ukuran header secara kontinu.
- Jam pada notch tertutup berada di tengah geometris.
- Ukur lebar teks sebelum menentukan ruang indikator sebelahnya.
- Referensi jarak minimum antara teks jam dan visualizer: **10 px**.
- Sembunyikan indikator tambahan pada frame yang terlalu sempit agar header tetap terbaca.

### Tombol

| Elemen Luma | Ukuran visual | Area interaksi |
| --- | --- | --- |
| Play/pause utama | Lingkaran 34 px; simbol sekitar 12–13 px tinggi | 34 × 34 px |
| Previous/next | Simbol 12 px tinggi | 36 × 34 px |
| Settings | Ikon 20 px | 44 × 28 px |
| Tombol teks | Teks sekitar 11 px; tinggi 24–30 px | Seluruh bounds tombol |

Tombol utama memiliki penekanan yang jelas tanpa mengambil alih halaman. Secondary action dapat berupa teks dengan latar transparan. Destructive action memakai label yang eksplisit dan konfirmasi yang dekat dengan tindakan.

Area klik tetap stabil selama ikon membesar saat hover. Untuk aplikasi touch, perbesar target interaksi menuju 44–48 px sebagai adaptasi platform, sambil mempertahankan proporsi ikon.

### Input dan editor

- Label pendek berada dekat dengan nilai.
- Focus ditandai outline/underline mint dan caret yang terlihat.
- Seleksi teks memakai hijau gelap.
- Error muncul di dalam panel dan mempertahankan isi yang sudah diketik.
- Save dan Cancel mudah ditemukan.
- Editor tetap terbuka saat pointer keluar.
- Gunakan Tab, Enter, Escape, dan navigasi teks sesuai fungsi kontrol.

Tambah tugas, pengaturan, dan formulir pendek tetap berada di permukaan aplikasi. File picker sistem boleh digunakan saat memilih file; setelah selesai atau dibatalkan, pulihkan fokus, status pointer, dan aturan auto-close.

### Navigasi

Navigasi reguler Luma mempertahankan titik kecil di bagian bawah:

- Tidak aktif: 4 × 3.5 px, warna `#686874`.
- Aktif: pill 15 × 3.5 px, warna mint.
- Jarak antarindikator: sekitar 4.5 px.
- Panah samping sederhana, dengan area klik yang lebih lapang.

Pada halaman Settings yang lebih luas, gunakan tab teks dengan underline aktif tipis. Referensi underline Luma: 52 × 2 px.

Untuk banyak halaman, gunakan tab atau sidebar yang sesuai skala aplikasi. Titik halaman cocok untuk sejumlah kecil halaman yang setara.

### Daftar dan status

- Gunakan baris yang konsisten, ikon kecil, teks utama, dan metadata yang redup.
- Pemisah cukup tipis; item tidak perlu menjadi kartu terpisah.
- Status kosong menjelaskan langkah berikutnya dalam satu atau dua kalimat pendek.
- Progres berbentuk garis atau ring yang tipis.
- Gunakan persentase hanya ketika total pekerjaan diketahui.
- Status rekaman menampilkan titik merah dan durasi; informasi ini tetap mendapat ruang pada mode minimal.

### Drag file dan feedback drop

Hover file yang didukung membuka halaman Shelf melalui event drag Windows, tanpa menunggu drop. Pertahankan wadah selama drag berlangsung; DragLeave/cancel melepas penahanan itu agar notch kembali menutup. Jangan mengganti formulir yang sedang diedit atau mengaktifkan fitur yang telah dimatikan.

Feedback drop berasal dari koordinat pelepasan pointer, dikonversi ke logical pixel. Gunakan dua gelombang tipis dengan jeda 80 ms, radius sekitar 5–103 px, ease-out cubic dan alpha kuadratik yang turun ke nol dalam 600 ms. Warna mengikuti aksen mata. Clip efek ke path notch yang sama dengan permukaannya, termasuk sudut membulat, tanpa mengubah ukuran panel atau membungkus konten dalam kartu baru. Hentikan frame clock setelah efek selesai/tersembunyi.

### Sapaan pembukaan

Saat cold launch, gunakan permukaan notch yang sama untuk mata tersenyum, judul **Welcome** dan satu kalimat pendek. Referensi Luma menahannya sekitar 1.8 detik; sapaan mendapat prioritas atas overlay status awal, dan interaksi pengguna dapat langsung membukanya. Settings/Launcher yang diminta langsung tetap mendapat prioritas. Status sistem pertama seperti brightness menjadi baseline senyap, bukan notifikasi perubahan.

### Notifikasi

Notifikasi berkembang dari wadah yang sudah terlihat. Referensi Luma memakai dua mata vektor di kiri, judul 14 px bold, dan deskripsi sekitar 11 px. Avatar selalu mata yang menyesuaikan status, tanpa badge lingkaran. Preview gambar clipboard ditempatkan di kanan agar identitas mata tetap terbaca.

- Durasi transient umumnya 4–5 detik, mengikuti kebutuhan aktivitas.
- Preview clipboard tetap muncul di browser: 700 ms sejak mulai membuka, lalu transisi tutup 180 ms. Notifikasi sesaat lain di browser memakai timing yang sama. Pertahankan riwayat dan akses halaman Clipboard; kartu kontrol mikrofon/download mengikuti kebijakan konteksnya sendiri.
- Kondisi yang terus sama tidak terus memulai ulang notifikasi.
- Mata memiliki ekspresi lokal per kartu, terpisah dari antrean mata idle: volume naik melebar/naik, volume turun merendah, mute menyipit, mikrofon menyimak, download melirik bawah, clipboard bermata centang, offline bingung, charger tersenyum, dan selesai antusias.
- Gerakan avatar dibatasi 1.6 detik lalu diam; status mikrofon/download yang sama tidak me-reset waktunya. Sakelar ekspresi mematikan gerakan sambil mempertahankan identitas mata. Respons mikrofon/musik bersifat simbolis, tanpa analisis audio.
- Perubahan volume beruntun memperbarui isi dan mata pada wadah yang sedang terlihat, sehingga morph tidak dimulai ulang setiap penekanan tombol.
- Catat kondisi awal sebagai baseline yang senyap.
- Gabungkan event berulang dan burst yang mewakili kejadian yang sama.
- Tindakan pengguna dan editor yang sedang diisi mendapat prioritas.
- Status yang perlu dipantau terus-menerus memiliki indikator ringkas setelah notifikasi selesai.

## 7. Sistem animasi

### Timing referensi

| Gerakan | Durasi | Kurva/perilaku |
| --- | --- | --- |
| Membuka atau memperluas wadah | 380 ms | Bounce kecil, satu overshoot |
| Menutup atau mengecilkan wadah | 300 ms | Bounce kecil menuju ukuran akhir |
| Berpindah halaman | 340 ms | Ease-out quint, geser horizontal |
| Hover tombol masuk/keluar | 140 ms | Ease-out cubic; skala 1.00 → 1.05 |
| Pointer keluar sebelum auto-close | 90 ms | Delay singkat, lalu transisi menutup |
| Jam ↔ mata idle | 380 ms | Smoothstep, gulir vertikal |
| Masuk/keluar ekspresi aktivitas | 280 ms per sisi | Smoothstep, gulir vertikal |
| Ekspresi aktivitas | 1.6–4 detik | Selesai lalu kembali ke status utama |

Target penjadwalan animasi: **60 Hz**, sekitar **16.67 ms per frame**.

### Kurva yang dapat dipakai ulang

```js
const clamp01 = t => Math.min(1, Math.max(0, t));
const lerp = (a, b, t) => a + (b - a) * t;

function easeOutCubic(t) {
  return 1 - (1 - clamp01(t)) ** 3;
}

function easeOutQuint(t) {
  return 1 - (1 - clamp01(t)) ** 5;
}

function smoothstep(t) {
  t = clamp01(t);
  return t * t * (3 - 2 * t);
}

function lumaBounce(t) {
  const x = clamp01(t) - 1;
  return 1 + 1.9 * x ** 3 + 0.9 * x ** 2;
}

// Wadah: interpolasikan dari geometri yang sedang terlihat.
const progress = lumaBounce(elapsedMs / 380);
const width = lerp(fromWidth, toWidth, progress);
const height = lerp(fromHeight, toHeight, progress);

// Hover: ubah tampilan, pertahankan area hit testing.
const scale = lerp(1, 1.05, easeOutCubic(elapsedMs / 140));
```

`lumaBounce` mencapai overshoot sekitar 3% dari jarak interpolasi. Nilai progresnya boleh melewati 1; clamp waktu sebelum menghitung kurva. Pertahankan batas ukuran minimum agar panel sangat tipis tetap terlihat.

Untuk implementasi JavaScript, hitung progres dari waktu monotonik seperti `performance.now()` menggunakan `requestAnimationFrame`. Contoh di atas menunjukkan kurva dan nilai per frame, bukan loop animasi lengkap.

### Aturan kontinuitas

- Buka dan tutup dapat dibalik saat berlangsung. Mulai transisi baru dari ukuran dan posisi yang sedang terlihat.
- Origin mengikuti titik ikat wadah: notch bertahan pada tengah tepi atas; panel biasa mengikuti titik ikat layoutnya.
- Header tetap menjadi satu objek selama ekspansi, tanpa salinan jam/indikator yang bertumpuk.
- Isi boleh masuk dengan fade ringan setelah wadah mulai terbuka. Kontrol hanya menerima klik ketika sudah cukup terlihat.
- Fade isi adalah pendamping perubahan bentuk. Pergantian jam dan mata tetap memakai gulir vertikal.
- Swipe menggeser isi yang di-clip; header, panah, dan indikator halaman tetap berada di tempatnya.
- Input navigasi cepat menyimpan tujuan berikutnya yang terakhir agar antrean tidak memanjang.
- Hover yang berubah arah melanjutkan dari skala saat ini.
- Bounce hanya muncul pada gerakan wadah yang sesuai. Daftar, teks, dan ikon tidak ikut memantul semuanya.

## 8. Maskot dan gerakan kecil

Maskot bersifat opsional untuk aplikasi baru. Bila digunakan, gambar dengan bentuk sederhana:

- Mata normal sekitar 10 × 15 px, jarak pusat sekitar 26–28 px.
- Pandangan bergeser beberapa pixel; referensi sekitar 5 px.
- Kedipan menurunkan tinggi mata menuju sekitar 1.5 px.
- Happy memakai lengkungan senyum; Excited memperbesar mata dan memberi dua kedipan.
- Curious melirik simbol yang muncul di dekatnya.
- Groovy memakai gerakan sederhana dan tidak memerlukan pengambilan sampel audio.
- Simbol pendamping kecil dan tetap terbaca pada ukuran asli.

Mata idle muncul sesekali, berlangsung sekitar tujuh detik, lalu kembali ke jam. Ekspresi aktivitas lebih singkat. Batasi antrean dan gunakan cooldown supaya ekspresi tetap memiliki arti.

Ekspresi mengikuti prioritas aktivitas: input pengguna, indikator rekaman, kontrol penting, dan mode game tetap diperhatikan. Jangan menjanjikan animasi sebelum suatu event sistem tersedia; contohnya event Windows lock baru memberi tahu aplikasi setelah sesi terkunci.

## 9. State, aksesibilitas, dan performa

| Keadaan | Perilaku desain |
| --- | --- |
| Idle | Tenang; tidak menjalankan loop render yang tidak diperlukan |
| Hover | Feedback ringan dan target interaksi yang stabil |
| Focus keyboard | Penanda fokus jelas dan urutan navigasi masuk akal |
| Editing | Draft terjaga, error lokal, tidak auto-close |
| Loading | Status jelas; kontrol lain tetap merespons |
| Success | Feedback singkat, kemudian kembali ke tampilan utama |
| Error | Pesan yang menjelaskan masalah dan tindakan berikutnya |
| Disabled | Terlihat berbeda dan tidak dapat dieksekusi |
| Interrupted | Transisi dilanjutkan dari keadaan visual saat ini |

Untuk aplikasi baru:

- Sediakan akses keyboard untuk tindakan penting dan nama aksesibel pada tombol ikon.
- Jangan mengandalkan hover atau warna saja untuk menjelaskan fungsi.
- Periksa kontras, skala DPI, teks panjang, dan ruang antarindikator.
- Sediakan pilihan **Reduced motion**: hilangkan overshoot dan dekorasi bergerak, dengan transisi singkat atau perubahan langsung. Luma 1.16.0 belum memiliki pengaturan Reduced motion khusus; ini pedoman adaptasi.
- Hentikan frame timer setelah animasi selesai atau indikator tidak terlihat.
- Kerjakan I/O dan pencarian yang berat di luar jalur render/input.
- Pakai cache dan daftar yang dibatasi; virtualisasikan daftar panjang.
- Uji durasi frame, respons input, dan penggunaan memori pada perangkat sasaran.

Pada web, transform dan opacity cocok untuk banyak gerakan lokal. Morph ukuran wadah perlu diuji terhadap biaya layout dan paint. Pilih teknik sesuai renderer, sambil menjaga titik ikat dan hasil visualnya.

## 10. Token awal untuk aplikasi web

Token ini menerjemahkan referensi visual ke CSS. Terapkan sesuai komponen; kurva bounce eksak tersedia pada fungsi JavaScript di atas.

```css
:root {
  color-scheme: dark;
  --surface-base: #000000;
  --surface-control: #24252a;
  --surface-field: #1c2633;
  --border-subtle: #222b38;
  --text-primary: #ffffff;
  --text-secondary: #85858e;
  --accent-primary: #7debd5;
  --accent-soft: #c7fff2;
  --accent-info: #69caff;
  --accent-focus: #baa9ff;
  --accent-danger: #ff5265;
  --action-primary: #245c4b;
  --selection: #315f57;
  --font-ui: "Segoe UI", system-ui, sans-serif;
  --space-1: 4px;
  --space-2: 8px;
  --space-3: 12px;
  --space-4: 16px;
  --space-6: 24px;
  --space-8: 32px;
  --radius-field: 10px;
  --radius-panel: 20px;
  --radius-pill: 999px;
  --duration-hover: 140ms;
  --duration-open: 380ms;
  --duration-close: 300ms;
  --duration-page: 340ms;
}
```

## 11. Bahasa produk dan aset

- Gunakan label konkret: Save, Cancel, Add files, Settings, Pause.
- Gunakan satu bahasa yang konsisten dalam satu alur.
- Jelaskan hasil dan tindakan berikutnya dengan kalimat pendek.
- Hindari istilah implementasi pada UI pengguna.
- Ikon kontrol dibuat dengan vektor sederhana dan ketebalan yang konsisten.
- Artwork dipakai saat membantu konteks, seperti sampul musik.
- Identitas produk cukup terlihat pada nama dan aset yang relevan.
- Hindari ilustrasi besar pada setiap empty state, badge dekoratif berlebihan, atau komposisi kartu generik yang mengalahkan isi.

## 12. Kriteria penerimaan

Sebelum menyebut aplikasi baru memiliki gaya yang serupa, periksa:

- [ ] Layout terasa menyatu dan hierarki informasi mudah dibaca.
- [ ] Mint digunakan secara terarah; warna status konsisten.
- [ ] Tombol mudah ditemukan, dengan simbol dan target klik yang proporsional.
- [ ] Tidak ada teks atau indikator bertumpuk pada frame transisi.
- [ ] Buka/tutup memiliki bounce kecil dan dapat diinterupsi.
- [ ] Hover terasa ringan, tanpa membuat layout bergeser.
- [ ] Swipe mempertahankan elemen navigasi bersama.
- [ ] Editor dan pengaturan pendek berada dekat dengan konteksnya.
- [ ] Pointer keluar menutup panel dengan cepat ketika pengguna tidak sedang mengedit.
- [ ] Dialog file yang dibatalkan tidak meninggalkan state hover/fokus yang tersangkut.
- [ ] Notifikasi tidak berulang untuk kondisi yang sama.
- [ ] Animasi selesai dengan tepat dan tidak meninggalkan timer aktif.
- [ ] Keyboard, DPI, teks panjang, dan pengurangan gerakan diperiksa sesuai platform.

## 13. Brief siap salin untuk proyek lain

> Gunakan DESIGN.MD ini sebagai acuan visual dan motion. Buat antarmuka dengan permukaan hitam yang menyatu, teks putih dan abu-abu, serta aksen mint #7DEBD5. Kelompokkan isi melalui jarak dan pemisah tipis; batasi kartu dan dekorasi. Gunakan kontrol sederhana dengan ukuran visual proporsional dan target interaksi yang cukup luas. Terapkan ekspansi 380 ms dan penutupan 300 ms dengan overshoot kecil, perpindahan halaman horizontal 340 ms, serta hover maksimal 1.05 selama 140 ms. Transisi harus dapat diinterupsi dari keadaan visual saat ini. Pertahankan header dan hindari indikator bertumpuk. Formulir pendek serta pengaturan tetap dekat dengan konteksnya. Sesuaikan ukuran layout dan tipografi dengan produk baru; notch dan maskot bersifat opsional. Hentikan animasi saat selesai dan sediakan akses keyboard serta pengurangan gerakan sesuai platform.

## 14. Referensi implementasi di repository Luma

- [Warna, font, dan bentuk dasar](src/native/graphics.rs)
- [Layout dan komponen](src/native/ui.rs)
- [Kurva bounce, geometri header, dan frame clock](src/native/motion.rs)
- [Ease-out untuk perpindahan halaman](src/native/model.rs)
- [Hover, prioritas interaksi, dan transisi wadah](src/native/main.rs)
- [Mata idle dan pergantian vertikal](src/native/eyes.rs)
- [Ekspresi aktivitas](src/native/reactions.rs)
- [Mata notifikasi dan context-aware](src/native/notice_eyes.rs)
- [Formulir Water di dalam notch](src/native/water.rs)
- [Pengaturan](src/native/settings.rs) dan [launcher](src/native/launcher.rs)

Jika panduan ini disalin ke repository baru, pertahankan token dan prinsipnya; bagian referensi source dapat diganti dengan implementasi proyek tersebut.


### Ekspresi kontekstual tambahan

- Mengetik: dua oval membaca satu baris, kembali ke kiri lalu turun; gunakan interpolasi smoothstep agar perpindahannya tetap 60 Hz. Deteksi adalah hitungan aktivitas input, tanpa penyimpanan isi ketikan.
- Beban CPU/RAM: chevron saling menghadap, getaran subpixel dan satu tetes keringat yang jatuh. Picu setelah kondisi bertahan, bukan setiap lonjakan.
- Copy: dua kotak membulat dengan centang hitam, squash/stretch kecil, lalu kembali ke jam. Respons boleh mengambil alih gerak mengetik.
- Night Light: amber #FFB454 dengan opacity 0.7–1 dan skala 0.96–1.02; warna ini menjadi isyarat kondisi layar, sedangkan tema pengguna tetap tersimpan.
- Offline: tinggi mata asimetris dengan tanda tanya kecil yang bergerak dan berdenyut di tengah.

Respons berlangsung singkat, mengantre dengan batas waktu dan cooldown, serta mengalah pada hover, editor, game, perekaman dan sesi terkunci. Frame clock berhenti setelah selesai. Perubahan status awal membentuk baseline senyap; baca metadata sistem dan jangan mengubah pengaturan perangkat untuk memicu ekspresi.


### Widget komunitas

Widget aktif menjadi halaman carousel sendiri dengan identitas stabil dan transisi halaman yang sama. Marketplace adalah pengelola instalasi/urutan; pengelola memakai daftar dengan pemisah tipis. Semua halaman widget berukuran 560 × 276 px, dengan kanvas elemen 488 × 164 px di bawah header dan kontrol halaman. Titik navigasi tetap di bawah dan memakai jendela maksimal 13 penanda saat jumlah halaman bertambah.

Editor layout tetap di notch: preview skala setengah di kiri, inspector di kanan, pilihan 1–3 kolom, Span, urutan, Title/Body, alignment dan sumber data. Full preview menggunakan renderer dan perhitungan grid yang sama dengan halaman tersimpan. Save memvalidasi tinggi layout agar komponen tidak menimpa header/footer; Cancel membuang draft. Tidak ada jendela editor terpisah.

Widget API 2 menyatakan teks, metrik, tombol dan pemisah beserta data/action yang didukung. Luma mengatur font, ukuran komponen, clipping, warna tema dan hover zoom. Paket komunitas tetap mengikuti bahasa visual aplikasi tanpa memasukkan CSS/HTML atau frame loop sendiri.
