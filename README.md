# Luma 1.2.0

Desktop notch untuk Windows, dibangun ulang memakai **Rust dan API Windows native** berdasarkan analisis MCP REA + Ghidra terhadap aplikasi referensi. Nama, ikon, dan ilustrasi kini memakai identitas **Luma**. Source utama ada di `src/native`; runtime aplikasi tidak memakai WPF, .NET, Electron, atau WebView.

## Jalankan

- Installer: `dist/LumaSetup.exe`, pemasangan per pengguna tanpa administrator.
- Portable: `dist/Luma/Luma.exe`; tidak memerlukan runtime .NET terpisah.
- Windows 10 1809 atau lebih baru / Windows 11 x64.

Tutup versi WPF lama sebelum menggunakan Luma. Build lama diarsipkan di `analysis/legacy-releases`; prototipe C# ada di `analysis/wpf-prototype` dan bukan produk yang dikemas saat ini.

Hover notch di tengah atas layar untuk membuka. Gunakan panah, titik halaman, roda mouse, tombol kiri/kanan, atau geser pada area kosong untuk berpindah halaman. Klik kanan atau ikon tray membuka pengaturan dan Exit.

Tampilan 1.2.0 memakai satu permukaan hitam tanpa kartu besar: informasi musik sejajar dengan sampul, timer fokus di tengah, progres air berupa garis, dan daftar tugas memakai pemisah tipis. Navigasi tetap menggunakan titik halaman dan panah samping. Kontrol musik memakai ikon vektor sederhana; tombol play/pause berdiameter 34 px dan ikon previous/next setinggi 12 px, dengan area klik yang lebih luas daripada ikonnya.

## Gerakan dan performa

- Penjadwalan animasi memakai high-resolution waitable timer pada 60 Hz, dengan deadline berikutnya dihitung dari waktu target. Tidak menambah antrean frame saat terlambat.
- Buka 380 ms dan tutup 300 ms, memakai overshoot kecil sekitar 3% lalu kembali ke ukuran akhir. Arah dapat dibalik saat penutupan berlangsung tanpa meloncat ke ukuran penuh.
- Kursor keluar selama 90 ms memulai penutupan pada frame berikutnya. Pengingat dan editor tetap dapat berinteraksi normal.
- Ikon baterai/charging dan jam memakai satu header yang tetap hadir. Jam berada tepat di tengah notch saat tertutup. Posisi, radius ikon dan ukuran jam mengikuti lebar notch secara kontinu; tanggal muncul di ruang yang terbuka tanpa menimpa jam.
- Geser halaman 340 ms, dengan ease-out, clipping, dan antrean tujuan terakhir saat input cepat. Header, panah dan indikator tetap diam.
- Timer frame dibatalkan ketika animasi selesai. Jam dan pengingat diperiksa sekali per detik; gambar tidak digambar ulang untuk setiap perubahan timeline media yang tidak mengubah tampilan.
- Sampul media didekode ke cache maksimum 256 px; byte sampul berbagi kepemilikan tanpa salinan setiap pembaruan.

Angka pengukuran build final, metode, interval frame, dan perbandingan dengan binary asli tersedia di [laporan native](analysis/LUMA_NATIVE.md). Pengukuran frame adalah waktu pengiriman render ke Windows, bukan jaminan setiap frame tampil di monitor dalam semua kondisi.

## Fitur

- Musik Windows SMTC: judul, artis, sampul, play/pause, previous/next, seek, dan panel lirik LRCLIB.
- Pomodoro: 25 menit fokus, 5 menit jeda pendek, 15 menit jeda panjang setelah empat sesi; pause, reset dan bunyi akhir.
- Air minum: botol, target harian, jam pengingat, catatan, progres, grafik per jam dan snooze. Default 500 ml / 2000 ml / 08:00–17:00.
- Shelf: drop file/folder, buka, drag keluar, hapus referensi dan clear. Penghapusan referensi tidak menghapus file aslinya.
- Tugas: tambah dan edit langsung di dalam notch, kolom judul dan pengingat, Save/Cancel, selesai, hapus lewat klik kanan serta jumlah selesai hari ini. Mendukung Tab, Enter, Escape, panah, Home/End, seleksi, Unicode dan clipboard Ctrl+A/C/X/V. Notch tetap terbuka saat mengisi formulir.
- Tray: startup Windows, mascot, minimal notch, About dan Exit.
- Overlay volume, Caps Lock, bahasa keyboard, jaringan, charger/baterai, serta brightness jika perangkat melaporkannya. Bersembunyi saat aplikasi foreground memenuhi layar.

Data ada di `%LOCALAPPDATA%\Luma\state.json`; `LUMA_DATA` menentukan folder lain. Pada penggunaan pertama, JSON prototipe di `%LOCALAPPDATA%\NusaRebuilt` dapat disalin secara logis ke Luma tanpa menimpa file lamanya. Data teks binary asli tidak diimpor otomatis.

## Build dan pengujian

Rust stable dengan target MSVC x64 dan Visual C++ Build Tools diperlukan. Workspace ini sudah memiliki toolchain lokal di `tools/rust`; skrip memakainya tanpa mengubah PATH sistem. Dependensi dikunci oleh `Cargo.lock`.

```powershell
.\build.ps1 -Installer
.\test.ps1
python analysis/probe_motion.py
python analysis/benchmark_native.py
```

Installer memakai Inno Setup dari `tools/innosetup/tools/ISCC.exe` atau PATH. `test.ps1` menjalankan unit test Rust, render lima halaman, antrean transisi, penyimpanan, input editor tugas di dalam notch, pengaturan air Win32 dan integrasi media melalui audio lokal senyap. Probe kontrol dan gerakan memakai Python; benchmark memerlukan `psutil`. Probe gerakan memindahkan pointer sebentar pada jendela uji dan mengembalikannya jika pengguna tidak memindahkannya sendiri.

Setiap folder `LUMA_DATA` memiliki single-instance guard sendiri agar pengujian tidak mengambil alih aplikasi pengguna. Probe kontrol menggunakan pesan input sintetis pada proses uji dengan `LUMA_SYNTHETIC_INPUT=1`, tanpa menangkap atau memindahkan pointer sistem.

Bukti mentah ada di folder `analysis/luma-verification-*`, `analysis/luma-motion-*`, dan `analysis/luma-memory-*`. `LUMA_TRACE_FRAMES=1` mengaktifkan pencatatan frame khusus diagnostik; penggunaan normal tidak menyimpan trace.

Repository Git memuat source, aset, skrip dan laporan. Paket di `dist`, toolchain, binary referensi serta log/screenshot hasil pengujian disimpan lokal; jalankan skrip di atas untuk membuatnya kembali.

## Aset dan batas kesamaan

Ikon aplikasi, tray, installer dan ilustrasi musik dibuat menggunakan skill **imagegen**. Berkas asli dan prompt final lengkap disimpan di [assets/README.md](assets/README.md). Aset final tertanam dalam executable.

Luma merupakan implementasi independen, **belum identik 100%** dengan aplikasi referensi. Algoritma tegukan/refill dan jadwal air asli belum dipulihkan seluruhnya; Drink menambahkan satu ukuran botol. Ikon shelf memakai simbol file/folder, belum thumbnail gambar. Baterai headset Bluetooth dan watcher koneksi perangkat audio belum dipindahkan ke versi Rust. Lirik daring, previous/next pada berbagai pemutar, drag keluar lintas aplikasi, brightness, startup login dan konfigurasi multi-monitor masih memerlukan pengujian perangkat nyata tambahan. Editor tugas digambar di dalam notch; pengaturan air memakai dialog Windows native. Tampilan tidak diklaim identik piksel demi piksel.

## Atribusi dan bukti

Referensi asli Nusa dibuat oleh **Rama**. [Laporan reverse engineering](analysis/REVERSE_ENGINEERING.md) mencatat alamat fungsi, batas pemulihan perilaku, hash dan bukti REA/Ghidra. `NusaSetup.exe` dan payload aslinya tidak dimodifikasi. Luma tidak mengklaim sebagai source code asli yang dipulihkan atau rilis resmi pengembang referensi.

Lirik: [LRCLIB](https://lrclib.net/). Installer: Inno Setup 6.7.0. Ekstraksi penelitian: InnoUnp Unicode 2.71.2.
