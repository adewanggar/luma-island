<h1 align="center">
  <img src="assets/luma-icon.png" width="44" alt="" align="absmiddle"> Luma
</h1>

<p align="center">
  <strong>Musik, lirik, dan timer fokus di tepi atas layar Windows.</strong><br>
  Arahkan kursor ke tengah atas layar untuk membuka notch. Geser kursor keluar untuk menutupnya.
</p>

<p align="center">
  <a href="https://github.com/adewanggar/luma-island/releases/latest/download/LumaSetup.exe"><strong>↓ Unduh Luma untuk Windows x64 (.exe)</strong></a>
  &nbsp;·&nbsp;
  <a href="https://github.com/adewanggar/luma-island/releases/latest">Catatan rilis</a>
</p>

<p align="center">
  <a href="#mulai">Mulai</a> &nbsp;·&nbsp;
  <a href="#lirik-youtube">Lirik</a> &nbsp;·&nbsp;
  <a href="#galeri">Galeri</a> &nbsp;·&nbsp;
  <a href="#pintasan">Pintasan</a> &nbsp;·&nbsp;
  <a href="PANDUAN.md">Panduan</a>
</p>

<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: no-preference)" srcset="docs/media/luma.webp">
    <img src="docs/media/luma.jpg" width="960" alt="Dua mata Luma di atas layar laptop berubah menjadi pemutar musik dengan sampul, bilah waktu, dan kontrol lagu.">
  </picture>
</p>

**Luma 1.21.0** berjalan di Windows 10 versi 1809 ke atas dan Windows 11 x64. Aplikasi ini dibuat dengan Rust dan API Windows native. Saat kamu membuka browser, notch mengecil menjadi garis tipis agar tab tetap mudah diklik.

## Mulai

1. [Unduh LumaSetup.exe](https://github.com/adewanggar/luma-island/releases/latest/download/LumaSetup.exe). Jika sudah memakai Luma, pilih **Exit** dari ikon Luma di area notifikasi Windows.
2. Jalankan installer tanpa akses administrator. Jika kamu memperbarui aplikasi, pengaturan dan data tetap tersimpan.
3. Arahkan kursor ke tengah atas layar, lalu ke garis bawah panel untuk melihat deretan ikon. Pilih halaman yang ingin kamu pakai lewat **Settings → Features**, lalu klik **Save**.

Installer belum ditandatangani secara digital. Lihat [catatan rilis](https://github.com/adewanggar/luma-island/releases/latest) untuk memeriksa SHA-256 berkas yang kamu unduh.

<details>
<summary>Membuat versi portabel atau installer dari kode sumber</summary>

Siapkan Rust stable dengan target MSVC x64, Visual C++ Build Tools, dan Windows SDK. Buka PowerShell di folder proyek setelah mengunduh atau mengkloning repositori ini.

```powershell
.\build.ps1
.\dist\Luma\Luma.exe
```

Pasang Inno Setup 6 dan pastikan `ISCC.exe` tersedia di `PATH`. Jalankan perintah berikut untuk menghasilkan `dist\LumaSetup.exe`.

```powershell
.\build.ps1 -Installer
```

Berkas di `dist` dibuat saat proses build dan tidak disertakan dalam unduhan kode sumber. Lihat [panduan build dan pengujian](PANDUAN.md#build-dan-pengujian) untuk detailnya.

</details>

## Lirik YouTube

Putar lagu di YouTube atau pemutar yang mendukung kontrol media Windows. Buka **Music → Lyrics** untuk melihat baris yang sedang dinyanyikan. Klik baris lain untuk melompat ke bagian itu jika pemutar mendukungnya.

<p align="center">
  <img src="docs/media/music-lyrics.png" width="640" alt="Panel Lyrics dengan kontrol musik di kiri, baris aktif yang lebih besar di kanan, serta tombol Align lyrics.">
</p>

- **Video punya intro tambahan?** Pilih **Align lyrics**, lalu klik baris tepat saat vokalnya mulai. **Reset** menghapus koreksi.
- **Sedang membaca bagian lain?** Klik **Follow song** atau tunggu lima detik selama lagu diputar.
- **Muncul Untimed lyrics?** LRCLIB hanya menyediakan teks untuk versi yang ditemukan. Gunakan roda mouse untuk membacanya.

## Galeri

### Suara dan agenda

Di **Mixer**, kecilkan volume musik tanpa mengubah volume panggilan di aplikasi lain. Di **Daily**, pilih kota untuk melihat cuaca dan impor kalender `.ics` agar jadwal hari ini muncul di sampingnya.

<p align="center">
  <a href="docs/media/mixer-apps.png"><img src="docs/media/mixer-apps.png" width="394" alt="Volume Spotify, Chrome, dan Discord diatur terpisah di Mixer."></a>
  <a href="docs/media/daily-weather.png"><img src="docs/media/daily-weather.png" width="394" alt="Cuaca Bandung dan kalender bulanan di Daily."></a>
</p>

### Tema dan widget

Pilih satu dari delapan warna di **Appearance** atau masukkan kode HEX sendiri. Buka **Create a widget** untuk menyusun halaman baru atau impor [contoh widget](widget-examples/daily-space.luma-widget.json).

<p align="center">
  <a href="docs/media/theme-lilac.png"><img src="docs/media/theme-lilac.png" width="394" alt="Pratinjau mata Luma berwarna lilac dan pilihan warna aksen."></a>
  <a href="docs/media/widget-builder.png"><img src="docs/media/widget-builder.png" width="394" alt="Editor widget dengan pratinjau halaman dan pengaturan kolom."></a>
</p>

### Waktu fokus

Saat kamu memulai **Focus**, sisa waktu tetap terlihat meski panel ditutup. Setelah 25 menit, mata Luma tersenyum dan dua nada lembut menandai waktu istirahat. Jeda berlangsung 5 menit, atau 15 menit setelah empat sesi.

## Pintasan

Tekan <kbd>Alt</kbd> + <kbd>Space</kbd> untuk membuka **Quick Launcher**. Jika pintasan itu sudah dipakai, coba <kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>Space</kbd> atau buka **Quick launcher** dari ikon Luma di area notifikasi.

| Ketik di launcher | Hasil |
| --- | --- |
| `>focus` | Mulai atau jeda timer fokus |
| `>mixer` | Atur volume tiap aplikasi |
| `/laporan` | Cari nama file yang memuat “laporan” |
| `>marketplace` | Jelajahi widget |
| `>settings` | Buka pengaturan |

Gunakan <kbd>↑</kbd> dan <kbd>↓</kbd> untuk memilih hasil, <kbd>Enter</kbd> untuk membukanya, dan <kbd>Ctrl</kbd> + <kbd>D</kbd> untuk menyimpan favorit.

## Memori dan privasi

Pada satu PC Windows 11, Task Manager menunjukkan **13,9 MB** untuk Luma saat idle. Pemakaian berubah sesuai aktivitas dan cara Windows menghitung memori. [Lihat hasil pengukuran dan perbedaan metrik](docs/MEMORI.md).

Riwayat clipboard aktif secara bawaan. Luma menyimpan teks, tautan, dan gambar di `%LOCALAPPDATA%\Luma`. Item tanpa pin kedaluwarsa setelah tujuh hari. Kamu bisa menjeda pencatatan atau mengubah masa simpan lewat **Settings → Clipboard**.

Saat kamu membuka lirik, Luma menggunakan judul lagu dan nama artis untuk mencari di [LRCLIB](https://lrclib.net/). Cuaca menggunakan kota dan koordinat yang kamu pilih melalui [Open-Meteo](https://open-meteo.com/). Widget GitHub dan pemantau situs juga menggunakan jaringan.

## Dokumentasi

- [Panduan pengguna](PANDUAN.md) mencakup File Shelf, tugas, pengingat minum, perekaman layar, dan pengaturan.
- [Panduan widget](WIDGETS.md) menjelaskan format JSON, tata letak, dan aksi.
- [Panduan desain](DESIGN.MD) memuat warna, tipografi, dan gerakan antarmuka.

Luma dikembangkan secara independen dengan referensi **Nusa** karya **Rama**. [Catatan riset](analysis/REVERSE_ENGINEERING.md) dan [kredit aset](assets/README.md) tersedia di repositori ini.
