# Panduan Luma 1.21.0

Luma menempatkan kontrol sehari-hari di tengah tepi atas layar Windows. Gunakan daftar berikut untuk langsung menuju fitur yang ingin dicoba. [Halaman proyek di GitHub](https://github.com/adewanggar/luma-island#readme) memuat animasi dan galeri tampilan.

| Kebutuhan | Panduan |
| --- | --- |
| Mulai menggunakan Luma | [Pemasangan](#pemasangan) · [Navigasi](#navigasi) · [Pengaturan](#pengaturan) · [Warna tema](#warna-tema) |
| Musik dan audio | [Lirik YouTube](#lirik-youtube-dan-pemutar-windows) · [Volume per aplikasi](#volume-per-aplikasi) |
| Bekerja dan beristirahat | [Focus, Water dan Tasks](#fokus-air-minum-dan-tugas) · [Pencarian](#quick-launcher) · [File Shelf](#file-shelf) |
| Alat desktop | [Clipboard dan Capture](#clipboard-dan-capture) · [System dan Daily](#system-monitor-dan-daily-overview) · [Widget](#widget-marketplace) |
| Perilaku notch | [Aktivitas otomatis](#aktivitas-otomatis) · [Notifikasi](#notifikasi) · [Ekspresi](#ekspresi-aktivitas-windows) |
| Pengembangan | [Performa](#gerakan-dan-performa) · [Build dan pengujian](#build-dan-pengujian) · [Atribusi](#atribusi-dan-bukti) |

## Pemasangan

Luma mendukung Windows 10 versi 1809 atau lebih baru dan Windows 11 pada PC x64.

- Jalankan **LumaSetup.exe** untuk memasang Luma di akun Windows kamu. Pintasan desktop dan opsi menjalankan Luma saat masuk ke Windows bisa dipilih saat pemasangan.
- Untuk versi portabel, jalankan **Luma.exe** langsung dari folder paket.
- Jika kamu mengunduh kode sumber dari GitHub, ikuti [langkah build](#build-dan-pengujian) untuk membuat paket.

Tutup Luma melalui menu **Exit** sebelum memperbarui. Installer mengenali versi yang sudah terpasang dan menawarkan **Update**, **Reinstall**, atau **Install older version**. Pemasangan ulang mempertahankan data dan preferensi. Jika masih menggunakan prototipe WPF lama, tutup juga aplikasi itu.

Data ada di `%LOCALAPPDATA%\Luma\state.json`; `LUMA_DATA` menentukan folder lain. Pada penggunaan pertama, JSON prototipe di `%LOCALAPPDATA%\NusaRebuilt` dapat disalin secara logis ke Luma tanpa menimpa file lamanya. Data teks binary asli tidak diimpor otomatis.

## Navigasi

Hover notch di tengah atas layar untuk membuka. Gunakan panah, ikon mini dock, roda mouse, tombol kiri/kanan, atau geser pada area kosong untuk berpindah halaman. Klik kanan atau ikon tray membuka pengaturan dan Exit.

Di luar sesi timer, saat browser seperti Chrome, Edge, Firefox, Brave, Opera atau Vivaldi aktif, notch tertutup otomatis menyusut menjadi garis 112 × 5 px agar tab browser tetap leluasa. Hover pada garis tetap membuka panel normal; keluar kursor menutupnya kembali menjadi garis. Ketika pindah ke aplikasi lain, ukuran biasa kembali dengan animasi singkat. Preferensi **Minimal notch** manual tidak berubah. Browser fullscreen tetap menyediakan garis yang bisa di-hover; indikator rekaman tetap mendapat prioritas dan terlihat saat merekam.

Arahkan kursor ke sisi panel untuk melihat panah atau ke garis bawah untuk membuka mini dock. Arahkan kursor ke ikon untuk melihat nama halamannya di samping mata Luma. Klik untuk berpindah. Setelah dua menit tanpa input di PC, mata Luma sesekali tampak mengantuk saat musik berhenti. **Idle eyes** mengatur visibilitas mata dan **Activity expressions** bersama **Context-aware notch** mengaktifkan reaksi kecil saat lagu diputar, tugas selesai, atau file dijatuhkan.

Saat musik diputar, notch kecil menampilkan sampul, judul, dan animasi bilah pemutar. Gerakan mata dan bilah mengikuti status pemutaran tanpa menganalisis audio. Di halaman Music, sampul berganti dengan transisi lembut, judul panjang bergulir dan baris lirik aktif tampil lebih besar jika lirik memiliki penanda waktu. Warna cahaya dan kontrol mengikuti sampul saat tersedia. Bilah posisi muncul jika durasi diketahui. Empat segmen pada Focus menunjukkan siklus dan progres sesi aktif. Water mengisi lingkaran sesuai persentase konsumsi dan menampilkan sisa target dalam ml. Pilih Chart untuk melihat konsumsi per jam. Mixer menggunakan ikon aplikasi Windows dengan inisial sebagai cadangan.

## Pengaturan

- Pengaturan menyatu di notch: klik **⚙** saat notch terbuka, **Luma Settings** di Start Menu, **Settings** di tray, atau ketik `>settings` di launcher. Notch melebar dengan animasi dan bounce ringan. Lima tab General, Features, Context, Clipboard dan Appearance memuat semua opsi tanpa jendela tambahan. **Save** menerapkan pilihan; **Close / Esc** membuang perubahan yang belum disimpan. Shortcut portable: `Luma.exe --settings`.
- Pilih fitur aktif di tab **Features**: Music, Focus, Water, Files, Tasks, Clipboard, Capture, System Monitor, Daily Overview, Per-app Volume Mixer, Widgets & marketplace dan Quick Launcher. Halaman yang mati dilewati oleh swipe, panah dan mini dock. Semua halaman boleh dimatikan; tombol Settings tetap tersedia. Music menghentikan layanan medianya, Focus dijeda, pengingat Water/Tasks tidak ditampilkan dan Clipboard berhenti mengumpulkan riwayat saat fiturnya mati. Data tetap tersimpan. Hentikan rekaman sebelum menonaktifkan Capture.
- Di tab **Context**, preview clipboard, kontrol mikrofon, indikator download, mode minimal saat bermain game, ekspresi mengetik dan ekspresi Night Light dapat diatur satu per satu. Di **Clipboard**, atur pengumpulan riwayat dan masa simpan; item pin tetap disimpan. **← / →** mengganti tab; **Tab**, **Space**, **Enter**, **Esc** mengoperasikan pengaturan melalui keyboard.

- Visualizer musik: lima batang bergerak naik-turun selama status musik Play, di notch tertutup maupun header saat terbuka. Animasi berhenti saat Pause atau indikator tersembunyi. Ini animasi status pemutaran, tanpa mengambil sampel audio.
- Idle mascot: dua mata oval sesekali menggantikan jam saat notch tertutup, melirik dan berkedip selama tujuh detik. Jam bergulir ke atas saat mata masuk dari bawah; saat kembali, mata turun dan jam masuk dari atas (380 ms). Hover/notifikasi menghentikannya; nonaktifkan melalui **Idle eyes** di Settings atau Luma Mascot di tray. Tidak aktif pada mode garis browser atau saat merekam layar.

- Tray: startup Windows, mascot, minimal notch, About dan Exit.

## Warna tema

Buka **Settings → Appearance**. Preview mata vektor di kiri melirik dan berkedip seperti idle mascot, sementara pilihan warna berada di kanan. Tersedia Mint, Sky, Lilac, Rose, Peach, Amber, Lime dan Ice; kolom **Custom HEX** menerima enam digit RGB (contoh `B6A0FF`) dengan seleksi, Backspace/Delete, panah, Ctrl+A dan paste Ctrl+V. Preview berubah langsung ketika warna dipilih atau HEX lengkap. **Save** menyimpan warna per pengguna; **Close / Esc** membuang perubahan yang belum disimpan. HEX yang belum lengkap tidak dapat disimpan.

Warna diterapkan pada mata idle/ekspresi, baterai, pilihan aktif, progres aksen utama, sakelar, seleksi dan tombol utama. Latar hitam dan warna informasi/error/rekaman mempertahankan fungsinya. Profil lama memakai Mint secara otomatis. Preview memakai renderer vektor native dan gerakan idle yang sama, tanpa WebView atau worker tambahan. Timer preview hingga 60 Hz hanya aktif selama Appearance terlihat, lalu berhenti ketika tab ditinggalkan, pengaturan ditutup, layar tersembunyi atau sesi dikunci. Referensi SVG yang bisa dipakai ulang ada di `assets/luma-theme-eyes.svg`.

## Lirik YouTube dan pemutar Windows

Buka **Music → Lyrics**. Luma menghitung posisi dari waktu pembaruan terakhir dan kecepatan pemutar Windows. Saat browser jarang mengirim posisi, lirik bertimestamp tetap bergerak selama lagu diputar. Luma meminta lirik lagu baru ke LRCLIB saat panel lirik terbuka.

- Klik baris lirik untuk memutar lagu dari sana jika pemutar mendukung seek. Gunakan roda mouse untuk membaca bagian lain. **Follow song** mengembalikan tampilan ke baris aktif, atau tunggu lima detik selama lagu diputar.
- Bila video memiliki intro tambahan, pilih **Align lyrics**. Klik baris tepat saat vokalnya mulai. Luma menggeser penanda waktu seluruh lirik tanpa memindahkan lagu. **Reset** menghapus koreksi. Koreksi juga dihapus saat lagu berganti.
- **Untimed lyrics** berarti hanya teks yang tersedia. Gulir untuk membacanya secara manual. Ketepatan waktu bergantung pada data dari pemutar dan kecocokan versi lagu di LRCLIB.

- Musik Windows SMTC: judul, artis, sampul, play/pause, previous/next, seek, dan panel lirik LRCLIB. Pencarian YouTube memisahkan artis/judul dari nama kanal dan menghapus label seperti Official Music Video. Versi lagu dan durasi membantu memilih hasil. Lirik tanpa timestamp tetap bisa dibaca dengan scroll; hanya lirik bertimestamp yang dapat dipakai untuk seek. Gangguan koneksi dan layanan sibuk memiliki pesan terpisah dengan klik untuk mencoba lagi. Pencarian berjalan di worker tersendiri agar kontrol musik tetap merespons.

## Volume per aplikasi

Buka halaman **Mixer** (halaman kesepuluh), atau cari `>mixer` melalui Quick Launcher. Notch melebar untuk menampilkan aplikasi yang memiliki sesi audio Windows: Spotify, Chrome, Discord, game, dan System sounds. Geser slider **0–100%** atau tekan ikon speaker untuk mute/unmute aplikasi tersebut. Volume master speaker tetap terpisah. Roda mouse menggulir jika ada lebih dari empat aplikasi.

Sesi dari executable yang sama digabung menjadi satu baris, termasuk proses Chrome dan sesi pada beberapa output aktif. **Mixed** menunjukkan volume antar-sesi berbeda; menggeser slider menyamakan sesi aplikasi itu. **Some sessions muted** berarti hanya sebagian sesi yang mute. Aplikasi yang belum membuat sesi audio akan muncul setelah mulai memutar suara; sesi pause/idle tetap dapat diatur selama masih tersedia. Sesi yang sudah berakhir dilepas, dan perubahan volume dari luar Luma ikut diperbarui. Aplikasi yang memakai audio exclusive atau tidak menyediakan sesi Windows yang bisa dikontrol mungkin tidak tersedia.

Mixer memakai [Windows ISimpleAudioVolume](https://learn.microsoft.com/en-us/windows/win32/api/audioclient/nf-audioclient-isimpleaudiovolume-setmastervolume) di worker COM terpisah. Pemantauan berjalan sekitar sekali per detik selama halaman terlihat, berhenti melakukan enumerasi saat tersembunyi, dan dilepas ketika fitur dimatikan. Pengaturan ada di **Settings → Features → Per-app volume mixer**. Profil sembilan halaman lama dipertahankan dengan Mixer ditambahkan di akhir; volume ditangani sesi audio Windows, tanpa memuat ulang pemutar atau mengambil sampel audio. Uji `Luma.exe --mixer-test` membuat dua stream senyap sementara milik proses uji dan hanya mengubah sesi tersebut.

## Fokus, air minum dan tugas

Saat timer Focus atau Break berjalan, notch tertutup menampilkan sisa waktu, cincin waktu tersisa, dan empat penanda siklus. Digit yang berubah bergulir selama 170 ms. Saat dijeda, jam kembali. Rekaman, notifikasi dan indikator mikrofon tetap mendapat prioritas. Mode minimal manual dan game menampilkan garis waktu tersisa.

Saat sesi Focus selesai, dua nada lembut mengiringi senyum Luma dan pengingat istirahat selama empat detik. Istirahat berdurasi 5 menit atau 15 menit setelah sesi keempat. Tekan Start untuk memulai istirahat. Jika animasi ekspresi dimatikan, senyum tetap terlihat tanpa gerakan.

- Pomodoro: 25 menit fokus, 5 menit jeda pendek, 15 menit jeda panjang setelah empat sesi; pause, reset dan bunyi akhir.
- Air minum: botol, target harian, jam pengingat, catatan, progres, grafik per jam dan snooze. **Settings** di halaman Water membuka formulir di dalam notch, dengan Save/Cancel, Tab, Enter, Esc, validasi dan konfirmasi reset catatan hari ini. Default 500 ml / 2000 ml / 08:00–17:00.
- Tugas: tambah dan edit langsung di dalam notch, kolom judul dan pengingat, Save/Cancel, selesai, hapus lewat klik kanan serta jumlah selesai hari ini. Mendukung Tab, Enter, Escape, panah, Home/End, seleksi, Unicode dan clipboard Ctrl+A/C/X/V. Notch tetap terbuka saat mengisi formulir.

## Quick Launcher

Tekan **Alt + Space** untuk membuka pencarian langsung di notch. Bila kombinasi itu sudah dipakai aplikasi lain, Luma mencoba **Ctrl + Alt + Space**; pintasan aktif ditampilkan di Luma Settings dan menu tray **Quick launcher**. Perintah portable `Luma.exe --launcher` membuka palette pada instance yang sudah berjalan.

- Cari aplikasi dari Start Menu dan katalog aplikasi Windows, termasuk aplikasi Store yang tersedia melalui AppsFolder.
- Cari nama file di Desktop, Documents dan Downloads; awali dengan `/` untuk hasil file saja. Pencarian nama dilakukan di worker, hingga lima tingkat subfolder, dengan batas waktu/jumlah item agar UI tetap responsif. Hasil parsial diberi label. File tersembunyi, reparse points dan folder pengembangan besar tertentu dilewati.
- Ketik alamat `https://…` atau domain seperti `example.com`, lalu Enter untuk membukanya. Bintang **☆ / ★** atau **Ctrl+D** menyimpan/menghapus favorit. Maksimal 24 favorit aplikasi, file, website atau perintah, tersimpan lokal dalam `launcher.json`.
- Awali dengan `>` untuk perintah Luma: Settings, Clipboard history, tambah tugas, screenshot area/layar, start/pause fokus, buka Downloads, dan stop rekaman.
- **↑/↓** memilih, **Enter** membuka, **Esc** menutup. Ctrl+A/C/X/V dan Unicode didukung. Palette tetap terbuka ketika kursor keluar saat mengetik; pindah ke aplikasi lain menutupnya. Rekaman yang sedang berjalan tetap memiliki indikator.

Katalog aplikasi baru dibuat saat launcher pertama kali dibuka dan di-cache; pencarian file tidak membaca isi dokumen atau mengirim kueri ke internet.

## File Shelf

Seret file atau folder lokal ke notch: halaman **File Shelf** otomatis terbuka sebelum file dilepas, termasuk dari mode garis browser. Notch tetap terbuka selama drag berada di atasnya. Lepaskan file di dalam notch untuk menyimpan referensinya; ripple lembut muncul dari titik drop, mengikuti warna tema dan memudar dalam 600 ms. File aslinya tetap di tempatnya. Membatalkan drag atau menyeret keluar mengembalikan perilaku penutupan otomatis. Fitur Shelf yang dimatikan, data drag yang tidak didukung, atau formulir yang sedang diedit tidak diambil alih.

- Shelf: drag file/folder ke notch untuk otomatis membuka halaman Shelf; drop memicu ripple dari posisi pelepasan. Mendukung buka, drag keluar, hapus referensi dan clear. Penghapusan referensi tidak menghapus file aslinya.

## Clipboard dan Capture

- Clipboard: halaman keenam menyimpan teks Unicode, URL, serta gambar yang disalin selama Luma berjalan. Klik baris untuk menyalin ulang, bintang untuk pin/unpin, dan × untuk menghapus satu item. Roda mouse menggulir daftar. Maksimal 100 item dengan 25 pin; gambar tersimpan di disk dan hanya tiga thumbnail yang di-cache.

Riwayat clipboard berada di `%LOCALAPPDATA%\Luma\clipboard`, terpisah dari clipboard history Windows dan tersimpan lokal. Default item tanpa pin kedaluwarsa setelah 7 hari. Klik **Auto** untuk berputar antara 1 jam, 1 hari, 7 hari, 30 hari, atau nonaktif; **Clear** mempertahankan pin. **Pause/Resume** mengatur pemantauan. Luma menghormati format pengecualian/history opt-out yang dijelaskan dalam [dokumentasi clipboard Microsoft](https://learn.microsoft.com/en-us/windows/win32/dataxchg/clipboard-formats). Riwayat sebelum Luma berjalan tidak diimpor.

- Capture: halaman ketujuh menyediakan Select area dan Full screen untuk PNG, serta Screen/Area untuk merekam MP4 H.264. Escape atau klik kanan membatalkan seleksi. Durasi dan titik merah tetap terlihat pada notch tertutup, termasuk mode minimal. Stop tersedia di notch, tray, serta Ctrl+Shift+R bila kombinasi tersebut tersedia. Keluar aplikasi menyelesaikan file MP4 yang sedang direkam.

PNG disimpan ke folder Pictures pengguna di subfolder `Luma`; MP4 ke Videos pengguna di subfolder `Luma`. Tombol Folder/Open membuka hasilnya. Full screen mencakup virtual desktop; rekaman dibatasi maksimal 1920 × 1080 pada target 30 fps sambil mempertahankan rasio layar/area. Perekaman saat ini **tanpa audio**. Encoder memakai Media Foundation Windows, tanpa proses FFmpeg. Notch dikecualikan dari capture menggunakan API Windows; pengecualian penuh memerlukan Windows 10 2004 atau lebih baru. Konten yang dilindungi dan secure desktop dapat tidak tertangkap. Saat `LUMA_DATA` diatur, hasil uji berada di subfolder `captures` dalam folder tersebut.

## System Monitor dan Daily Overview

- **System**, halaman kedelapan: persentase CPU, GPU dan RAM dengan tiga grafik mini, kecepatan upload/download serta suhu yang dilaporkan Windows. Sampel diperbarui setiap detik ketika halaman terlihat dan setiap lima detik saat tertutup dengan daya listrik, atau 15 detik saat memakai baterai atau Penghemat Energi. Riwayat dibatasi 60 sampel. Menonaktifkan halaman menghentikan worker monitor.
- CPU dan RAM memakai counter native Windows. GPU memakai counter **GPU Engine**, dengan persentase engine tersibuk; bukan penjumlahan persentase engine yang berbeda. Suhu memakai **Windows thermal zone**, bukan klaim suhu inti CPU. Dukungan GPU/sensor bergantung pada driver dan perangkat; data yang tidak tersedia ditampilkan **—**. Lalu lintas jaringan menghitung perubahan byte adaptor fisik yang aktif.
- **Daily**, halaman kesembilan: notch melebar menjadi 560 × 272 px untuk cuaca, kalender bulanan dan agenda. Pilih **Choose a city**, ketik minimal dua karakter, lalu pilih hasil dengan nama wilayah/negara. **↑/↓**, **Enter** dan **Esc** tersedia. Klik nama kota untuk menggantinya; pilihan disimpan per pengguna. Tidak ada kota default atau pelacakan lokasi otomatis.
- Cuaca menampilkan suhu Celsius saat ini, kondisi dan peluang hujan maksimum hari ini. Ikon kecil tetap terlihat di notch tertutup ketika tersedia data; jam tetap di tengah. Mode garis browser/game mempertahankan tampilan minimal. Data diperbarui sekitar 15 menit, dengan tombol refresh dan cache lokal saat koneksi terganggu. Data lama diberi penanda Cached; kegagalan koneksi memiliki status tersendiri.
- Kalender mengikuti tanggal/waktu Windows. Klik tanggal untuk melihat agenda, panah bulan untuk berpindah, dan **Today** untuk kembali. **Add event** membuka editor di notch: judul, waktu **HH:mm**, atau kosong untuk acara sepanjang hari. Tugas yang belum selesai tampil pada tanggal pengingatnya; tugas tanpa tanggal muncul hari ini. **Import .ics** menambahkan kalender dari berkas dan menampilkan peringatan jika ada format yang tidak didukung. Impor adalah salinan lokal; belum ada sinkronisasi akun Google/Outlook. Membatalkan pemilih berkas mengembalikan perilaku hover normal.

Pencarian kota memakai [Open-Meteo Geocoding](https://open-meteo.com/en/docs/geocoding-api) dengan data GeoNames; cuaca memakai [Open-Meteo Forecast](https://open-meteo.com/en/docs). API publik tidak memerlukan key untuk pemakaian nonkomersial; distribusi/pemakaian komersial perlu meninjau [ketentuan Open-Meteo](https://open-meteo.com/en/terms) dan menyediakan layanan/key yang sesuai. Tombol Open-Meteo dan GeoNames di Daily membuka atribusi penyedia. Hanya kueri kota dan koordinat lokasi yang dipilih dikirim ke penyedia cuaca, melalui HTTPS Windows WinHTTP di worker terpisah. Agenda dan isi tugas tidak dikirim.

Kota serta cuaca terakhir disimpan di `%LOCALAPPDATA%\Luma\weather.json`; acara kalender di `agenda.json`. Profil tujuh halaman lama otomatis mendapat dua halaman baru tanpa mengubah preferensi halaman sebelumnya, tugas, catatan air atau Shelf. System dan Daily bisa dimatikan melalui **Settings → Features**.

## Widget Marketplace

Setiap widget aktif sekarang menjadi **halaman notch sendiri**, muncul setelah halaman Marketplace. Swipe, panah, keyboard dan titik bawah menavigasi halaman bawaan maupun widget. **Installed → ↑/↓** mengatur urutan halaman widget; **On/Off** menyembunyikan atau menampilkannya kembali. ID halaman tetap sama saat urutan, nama atau versi berubah. **Settings → Features → Widgets & marketplace** menonaktifkan seluruh halaman widget dan worker-nya.

Buka `>marketplace` atau `>widgets` di Quick Launcher untuk memasang preset GitHub, monitor website, musik atau produktivitas. **Import widget** menerima file `.luma-widget.json`; metadata ditinjau sebelum **Install widget**. Paket versi lebih baru memperbarui widget dengan ID sama tanpa mengubah urutan/status aktif. Galeri awal tersedia offline, dan widget komunitas dibagikan melalui file JSON.

**Create a widget** membuka editor layout langsung di notch: preview di kiri, inspector di kanan. Tambahkan **Text, Metric, Button, Line**, pilih 1–3 kolom, atur **Span**, alignment, Title/Body dan urutan elemen. Teks/metrik dapat terhubung ke jam, tugas, air, Focus, musik atau metrik sistem yang sudah aktif; tombol bisa membuka halaman/website, mengontrol musik/Focus atau mencatat air. **Full preview** menampilkan ukuran sebenarnya. **Save widget** membuat halaman, sedangkan Cancel/Escape membuang draft. **Layout / Edit layout** di halaman widget mengedit susunannya, dan **Export** menghasilkan JSON untuk dibagikan. Menyimpan layout lama mempertahankan ID halaman dan menaikkan versi paket.

[Contoh halaman custom](widget-examples/daily-space.luma-widget.json) memakai API 2 dan bisa langsung diimpor. [WIDGETS.md](WIDGETS.md) menjelaskan grid, elemen, data binding dan action. Paket API 1 yang lama tetap diterima dan mendapat halaman sendiri; layout-nya bisa dikonversi melalui editor. Maksimal 24 widget/12 elemen per layout, paket 64 KiB. Layout yang melampaui kanvas ditolak dengan penjelasan di editor. Semua dirender native mengikuti tema Luma, tanpa runtime plugin baru.

GitHub hanya memakai repository publik, dan jumlah isu terbuka mencakup pull request. Website memakai HTTPS HEAD dan menunjukkan status sebenarnya; redirect tidak diikuti. Jaringan diperiksa hanya ketika halaman widget terlihat, setiap 5 menit untuk GitHub dan 60 detik untuk website. Refresh manual mengikuti jeda/backoff, tanpa cookies, token atau login Windows otomatis. Uji jaringan eksplisit: `Luma.exe --widgets-live-check`.

## Aktivitas otomatis

Aktif secara default; matikan **Context-aware clipboard, microphone, downloads and games** di Luma Settings bila tidak diperlukan.

- **Copy:** preview teks/link atau thumbnail gambar, klik untuk membuka riwayat. Hanya copy baru yang diizinkan monitor clipboard; replay dari Luma tidak memunculkan preview berulang. Preview tidak mengganggu editor atau rekaman.
- **Meeting/mikrofon:** saat sesi input audio aktif, kartu muncul sekali selama sekitar empat detik lalu kembali ke notch kecil. Pembaruan status mute tidak memperpanjang atau memunculkannya kembali. Hover notch untuk membuka kontrol, keluar dari hover untuk segera menutup; indikator kecil menunjukkan mic aktif/muted pada notch biasa. Kartu menampilkan aplikasi dan tombol mute/unmute **perangkat input tersebut**. Aplikasi meeting yang dikenali diberi label meeting; browser/recorder lain memakai “Microphone in use”. Ini kontrol mute perangkat Windows, sehingga mute internal Teams/Zoom bisa tetap aktif. Luma hanya membaca metadata sesi dan status mute, tidak merekam sampel audio.
- **Download:** memantau metadata file `.crdownload`, `.part`, dan `.download` di folder **Downloads Windows** (tanpa subfolder). Menampilkan byte yang telah masuk dan indikator aktivitas; total/persentase tidak ditebak. File lama saat startup tetap diam hingga berubah, unduhan yang berhenti bertambah diberi status waiting, dan rename ke file hasil menampilkan selesai. Download dengan tujuan lain atau aplikasi tanpa file sementara tersebut belum terdeteksi.
- **Game:** proses game umum, lokasi Steam, kelas Unity/Unreal, dan status D3D fullscreen Windows memicu notch garis minimal. Hover tetap membuka notch; popup ditahan selama mode game. Deteksi bersifat heuristik, bukan daftar lengkap semua game. Pergantian otomatis tidak mengubah pilihan minimal manual. Indikator rekaman tetap diprioritaskan.

Mikrofon diperiksa di worker setiap dua detik; download menggunakan notifikasi perubahan folder dan pemeriksaan metadata saat ada aktivitas. Animasi berhenti saat tidak dibutuhkan.

## Notifikasi

Setiap aplikasi benar-benar mulai kembali, notch menampilkan **Welcome** dengan mata bahagia selama sekitar 1.8 detik, lalu kembali ke tampilan biasa. Hover dapat langsung membuka notch. Membuka Settings/Launcher secara langsung tetap menuju panel yang diminta. Pembacaan brightness pertama dari Windows menjadi baseline senyap, dan nilai yang berulang tidak memunculkan notifikasi; perubahan brightness berikutnya tetap ditampilkan.

Preview copy tetap muncul di desktop maupun browser selama sekitar **0.7 detik**, kemudian menutup dalam **180 ms** (total sekitar 0.9 detik sejak mulai terbuka). Notifikasi sesaat lain yang muncul ketika browser aktif juga memakai durasi singkat ini. Riwayat Clipboard tetap dikumpulkan sesuai pengaturan dan dapat dibuka kembali lewat halaman Clipboard. Kartu kontrol mikrofon dan progres download mengikuti kebijakan konteksnya sendiri.

Semua avatar notifikasi memakai dua mata Luma yang mengikuti tema. Volume naik membuat mata membesar dan naik sedikit, volume turun membuatnya merendah, sedangkan mute menyipitkan mata. Brightness terang/redup memakai respons serupa. Mikrofon aktif memakai mata menyimak, download melirik ke bawah, download tertunda tampak menunggu, clipboard memakai mata centang, koneksi terputus tampak bingung, charger tersambung tersenyum, dan perangkat baru/download selesai memakai mata antusias. Notifikasi lain tetap memakai mata; tidak ada badge lingkaran pengganti.

Gerakan berlangsung paling lama 1.6 detik, lalu ekspresi diam selama kartu masih terlihat. Pembaruan status mikrofon/download tidak mengulang gerakan kecuali ekspresinya berubah. Menonaktifkan **Activity expressions** atau **Context-aware** mempertahankan mata statis pada notifikasi yang masih aktif. Preview gambar clipboard ada di kanan; tombol mikrofon dan progres download tetap berfungsi. Gerakan ini respons visual terhadap status, tanpa analisis suara atau worker tambahan.

- Notifikasi USB dan drive dipasang/dilepas di notch; drive menampilkan hurufnya. Event berulang disaring dan burst digabung selama 900 ms. Perangkat yang sudah terpasang saat startup tidak memunculkan popup. Menggunakan [notifikasi perangkat Windows](https://learn.microsoft.com/en-us/windows/win32/devio/registering-for-device-notification), tanpa polling perangkat.

- Overlay volume, Caps Lock, bahasa keyboard, jaringan, charger/baterai, serta brightness jika perangkat melaporkannya. Bersembunyi saat aplikasi foreground memenuhi layar.

Notifikasi jaringan hanya muncul ketika status tersambung/terputus berubah dan stabil selama 1.5 detik. Status awal dicatat tanpa popup. Event pembaruan adaptor/IP yang berulang digabungkan; validasi internet lokal/captive portal tidak dianggap sebagai sambungan baru. Pembacaan status yang gagal tidak dianggap sebagai putus koneksi. Pemantauan tidak menambah polling jaringan saat idle.

## Ekspresi aktivitas Windows

Atur **Activity expressions** di **Settings → General**. Ekspresi mengikuti sakelar Context-aware dan fitur terkait. Gerakan memakai vektor, tanpa gambar tambahan atau sampling audio. Ekspresi idle bergulir menggantikan jam, lalu kembali setelah 1.6–4 detik. Avatar kartu notifikasi mengikuti statusnya sendiri dengan gerakan singkat, lalu diam sampai kartu menutup. Ekspresi mengetik dan Night Light memiliki sakelar masing-masing di Settings → Context. Hover dan editor mendapat prioritas; mode game serta perekaman tetap tenang. Pada mode garis browser, ekspresi dapat muncul bersama notifikasi yang sedang terbuka. Antrean dibatasi satu ekspresi berikutnya, kedaluwarsa setelah 8 detik dan memiliki cooldown.

| Pemicu | Respons |
| --- | --- |
| Charger baru terhubung | Happy: dua lengkungan senyum, disusul simbol charging |
| Baterai turun melewati 20% | Sleepy: mata turun dan menyipit, sekali saat melewati ambang |
| Baterai mencapai 100% saat terhubung charger | Excited: mata membesar dan berkedip dua kali |
| Wi-Fi/jaringan atau akses internet Windows terputus / tersambung | Mata asimetris dengan tanda tanya berdenyut / Relieved membuka mata lalu berkedip |
| Perangkat Bluetooth yang sudah dipasangkan tersambung | Curious melirik simbol Bluetooth |
| Output audio berubah menjadi mute | Silent: mata menyipit dan simbol speaker mute |
| Musik mulai / lagu berganti saat memutar | Groovy: mata bergerak dengan beat sederhana; Now playing saat notch tertutup |
| Screenshot berhasil disimpan | Blink: kedipan cepat dan simbol kamera; kegagalan tidak memicu ekspresi |
| Copy teks atau link | Dua kotak membulat dengan centang, squash/bounce singkat, bersama preview clipboard |
| Download selesai | Excited: mata membesar, naik sebentar, lalu tanda centang |
| Timer fokus/jeda selesai | Awake: mata membesar dan berkedip |
| Windows lock / unlock | Sleep terpejam statis saat terkunci / Wake membuka perlahan saat kembali |
| Mengetik cepat | Mata membaca kiri ke kanan lalu turun satu baris; respons 2.6 detik dan jeda minimum 12 detik |
| CPU atau RAM ≥90% setidaknya 20 detik | Dua chevron tegang dengan goyangan kecil dan tetes keringat; cooldown 2 menit, perlu pemulihan CPU <75% atau RAM <80% untuk memicu lagi |
| Night Light baru aktif | Mata amber hangat dengan denyut lembut dan highlight, kemudian kembali ke jam |

Deteksi Wi-Fi dibedakan dari jaringan Ethernet dan tetap memakai debounce 1.5 detik. Bluetooth memakai event metadata perangkat pasangan, dengan baseline awal yang senyap; tidak melakukan pairing. Pendataan awal provider Windows dapat memerlukan sekitar 30 detik. CPU dibaca setiap lima detik dari counter Windows ketika ekspresi aktif, tanpa worker tambahan atau stress CPU. Indikator tidak ditampilkan terus-menerus untuk kondisi yang sama.

Windows mengirim notifikasi sesi setelah lock terjadi. Luma menyimpan tampilan Sleep dan menghentikan timer animasi selama terkunci; efek sebelum secure desktop menutup layar tidak dijamin dan penguncian tidak ditunda. Unlock memicu Wake. Tidak memasang hook Win+L dan tidak memanggil perintah lock/unlock.

Deteksi mengetik memakai notifikasi Raw Input keyboard tanpa menekan, memblokir, atau mengubah input. Luma hanya menghitung event key-down dalam jendela waktu pendek; karakter, kode tombol dan isi ketikan tidak disimpan. Kombinasi Ctrl/Alt/Windows diabaikan. Respons ditahan ketika notch sedang digunakan, saat mengedit, bermain game, merekam atau terkunci. Ekspresi lain seperti Copy dapat langsung mengambil alih respons mengetik. Menonaktifkan fitur melepas registrasi input.

Night Light dipantau lewat notifikasi perubahan registry dan parser terbatas untuk schema state Windows yang dikenal, tanpa mengubah pengaturan layar. Format ini bukan API Windows yang didokumentasikan; bila tidak dikenali, respons tetap tidak aktif. Pembacaan awal membentuk baseline yang senyap. Referensi schema: [Night Light state format](https://github.com/kvnxiao/win-nightlight-cli/blob/main/docs/nightlight-registry-format.md). Status internet berasal dari event konektivitas Windows; perubahan validasi internet hanya memicu ekspresi, bukan popup jaringan tersambung yang berulang. Semua gerakan tetap memakai vektor dan frame clock native yang berhenti setelah respons selesai.

`Luma.exe --activity-test` memeriksa counter CPU native dan baseline watcher Bluetooth tanpa mengubah sambungan perangkat. Suite UI merender semua 17 ekspresi dan memeriksa pergantian jam, prioritas hover/formulir/notifikasi, mode minimal/game, sakelar dan alur sesi sintetis.

## Gerakan dan performa

- Penjadwalan animasi memakai high-resolution waitable timer mengikuti refresh rate layar utama hingga 144 Hz saat berinteraksi. Saat terhubung ke listrik, animasi kontinu seperti visualizer dibatasi 60 Hz. Saat memakai baterai, Luma membagi laju layar menjadi interval teratur. Pada layar 144 Hz, target interaksi dan animasi kontinu masing-masing 72 dan 36 Hz. Saat Penghemat Energi Windows aktif, targetnya 48 dan 24 Hz. Luma tidak mengubah pengaturan layar atau daya Windows. Deadline berikutnya dihitung dari waktu target. Tidak menambah antrean frame saat terlambat.
- Buka 380 ms dengan pantulan sekitar 3%. Tutup 300 ms dan berhenti tepat pada ukuran akhir. Arah dapat dibalik saat penutupan berlangsung tanpa meloncat ke ukuran penuh.
- Kursor keluar selama 90 ms memulai penutupan pada frame berikutnya. Pengingat dan editor tetap dapat berinteraksi normal.
- Ikon baterai/charging dan jam memakai satu header yang tetap hadir. Jam berada tepat di tengah notch saat tertutup. Posisi, radius ikon dan ukuran jam mengikuti lebar notch secara kontinu; tanggal muncul di ruang yang terbuka tanpa menimpa jam.
- Geser halaman 310 ms. Judul dan penanda bergerak mengikuti halaman. Panah dan titik memudar selama 135 ms. Input cepat mengantrekan tujuan terakhir. Konten memudar saat berpindah dan naik 6 px saat dibuka. Mata idle mengikuti arah kursor selama tampil.
- Hover tombol membesar maksimal 5% dengan ease-out 140 ms; saat kursor keluar ukurannya kembali halus. Area klik tetap stabil dan timer berhenti setelah animasi selesai.
- Timer frame dibatalkan ketika animasi selesai. Jam dan pengingat diperiksa sekali per detik; gambar tidak digambar ulang untuk setiap perubahan timeline media yang tidak mengubah tampilan.
- Pergantian browser dikenali lewat executable proses jendela aktif dengan event foreground Windows. Aplikasi Electron seperti Codex/VS Code tidak dianggap browser hanya karena memakai kelas jendela Chromium. Tidak membaca isi tab atau halaman; pemeriksaan proses di-cache selama jendela/PID yang aktif tidak berubah. Hook menggunakan [SetWinEventHook](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwineventhook) dengan fallback pada tick yang sudah ada.
- Sampul media didekode ke cache maksimum 256 px; byte sampul berbagi kepemilikan tanpa salinan setiap pembaruan.

Pengukuran waktu pengiriman render ke Windows dan perbandingan dengan aplikasi referensi tercatat di [laporan native](https://github.com/adewanggar/luma-island/blob/main/analysis/LUMA_NATIVE.md). Waktu pengiriman tidak menjamin setiap frame tampil di monitor. Untuk penggunaan memori, lihat [pengukuran Luma 1.21.0](https://github.com/adewanggar/luma-island/blob/main/docs/MEMORI.md).

## Build dan pengujian

Gunakan Rust stable dengan target MSVC x64, Visual C++ Build Tools dan Windows SDK. Dependensi dikunci oleh `Cargo.lock`. Skrip mencari Cargo di `tools/rust/cargo/bin/cargo.exe`, lalu di `PATH`. Toolchain lokal tidak disertakan di Git.

Buka PowerShell di akar repositori untuk membuat paket portabel.

```powershell
.\build.ps1
.\dist\Luma\Luma.exe
```

Untuk membuat `dist\LumaSetup.exe`, pasang Inno Setup 6. Skrip mencari `ISCC.exe` di `tools/innosetup/tools` atau `PATH`.

```powershell
.\build.ps1 -Installer
```

Jalankan `cargo test --locked` untuk tes unit. Pengujian integrasi lengkap membutuhkan desktop Windows, Python dan Pillow. Tes tersebut menggunakan media lokal hening, menguji clipboard, serta mengambil gambar dan merekam area desktop secara singkat. Jalankan saat layar bebas dari informasi sensitif.

```powershell
.\test.ps1
```

Untuk mengukur gerakan dan penggunaan sumber daya, jalankan skrip berikut. Benchmark juga membutuhkan `psutil`.

```powershell
python analysis/probe_motion.py
python analysis/probe_motion.py --usage --battery
python analysis/probe_motion.py --saver
python analysis/benchmark_native.py
```

`test.ps1` menjalankan unit test Rust, render halaman bawaan, antrean transisi, hover, penyimpanan, editor tugas dan air di notch, kontrol clipboard/capture dan integrasi media melalui audio lokal senyap. PNG dan MP4 diuji lewat encoder/decoder native, termasuk rekaman pendek area desktop. Uji clipboard menyalin fixture sementara dan memulihkan format sebelumnya; bila semua format tidak dapat dipertahankan, uji tersebut dilewati tanpa mengubah clipboard. Probe kontrol memerlukan Python dan Pillow; benchmark memerlukan `psutil`. Probe gerakan memakai pesan sintetis pada jendela uji terpisah. Opsi `--physical` menggunakan pointer asli. Opsi `--usage` mengukur persentase CPU proses terhadap seluruh prosesor logis serta working set dan memori privat dalam MiB. Opsi `--battery` dan `--saver` menyimulasikan kebijakan animasi pada proses uji tanpa mengubah pengaturan Windows. Pengukuran ini tidak mengukur konsumsi listrik atau durasi baterai.

`python analysis/native_installer_probe.py analysis/luma-installer-verification` menguji clean install, upgrade, reinstall dan paket versi lama dengan AppId serta folder fixture sendiri, tanpa mengubah instalasi, startup atau shortcut Luma pengguna. `Luma.exe --lyrics-live-check` menguji pencarian LRCLIB untuk contoh MMG; jalankan dengan `LUMA_DATA` terpisah. `Luma.exe --weather-live-check` memeriksa geocoding/forecast aktual; `python analysis/native_weather_probe.py dist/Luma/Luma.exe analysis/luma-weather-live` memeriksa pemilihan kota dan cache melalui input native. Uji jaringan ini bergantung pada ketersediaan layanan, sehingga dipisahkan dari suite offline. `--monitor-test` dan probe Daily lokal menjadi bagian suite utama.

Setiap folder `LUMA_DATA` memiliki single-instance guard sendiri agar pengujian tidak mengambil alih aplikasi pengguna. Probe kontrol menggunakan pesan input sintetis pada proses uji dengan `LUMA_SYNTHETIC_INPUT=1`, tanpa menangkap atau memindahkan pointer sistem.

Probe browser memakai jendela fixture milik harness dengan identitas executable Chrome/Firefox serta aplikasi non-browser. Uji mencakup foreground event asli, area hover garis, buka/tutup, pindah aplikasi, browser fullscreen dan preferensi minimal. `LUMA_TEST_FOREGROUND=1` mengaktifkan observer pada profil sintetis tersebut; `0` mematikannya untuk baseline gerakan normal.

Bukti mentah ada di folder `analysis/luma-verification-*`, `analysis/luma-motion-*`, dan `analysis/luma-memory-*`. `LUMA_TRACE_FRAMES=1` mengaktifkan pencatatan frame khusus diagnostik; penggunaan normal tidak menyimpan trace.

Repository Git memuat source, aset, skrip dan laporan. Paket di `dist`, toolchain, binary referensi serta log/screenshot hasil pengujian disimpan lokal; jalankan skrip di atas untuk membuatnya kembali.

## Aset dan batas kesamaan

Ikon aplikasi, tray, installer dan ilustrasi musik dibuat menggunakan skill **imagegen**. Berkas asli dan prompt final lengkap disimpan di [assets/README.md](https://github.com/adewanggar/luma-island/blob/main/assets/README.md). Aset final tertanam dalam executable.

Luma merupakan implementasi independen, **belum identik 100%** dengan aplikasi referensi. Algoritma tegukan/refill dan jadwal air asli belum dipulihkan seluruhnya; Drink menambahkan satu ukuran botol. Ikon shelf memakai simbol file/folder, belum thumbnail gambar. Baterai headset Bluetooth dan watcher koneksi perangkat audio belum dipindahkan ke versi Rust. Ketersediaan lirik bergantung pada metadata pemutar dan katalog LRCLIB. Previous/next pada berbagai pemutar, drag keluar lintas aplikasi, brightness, startup login dan konfigurasi multi-monitor masih memerlukan pengujian perangkat nyata tambahan. Editor tugas dan pengaturan air digambar di dalam notch. Tampilan tidak diklaim identik piksel demi piksel.

## Atribusi dan bukti

Referensi asli Nusa dibuat oleh **Rama**. [Laporan reverse engineering](https://github.com/adewanggar/luma-island/blob/main/analysis/REVERSE_ENGINEERING.md) mencatat alamat fungsi, batas pemulihan perilaku, hash dan bukti REA/Ghidra. `NusaSetup.exe` dan payload aslinya tidak dimodifikasi. Luma tidak mengklaim sebagai source code asli yang dipulihkan atau rilis resmi pengembang referensi.

Lirik: [LRCLIB](https://lrclib.net/). Installer memakai Inno Setup 6. Ekstraksi penelitian: InnoUnp Unicode 2.71.2.
