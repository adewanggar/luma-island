# Luma 1.1.1: native Rust dan verifikasi

23 Oktober 2026. Binary `dist/Luma/Luma.exe`: 870,400 byte (850.0 KiB). SHA-256: `22a5c8459cdcc87370c92bad9030083ca1668a74a3e8c51d988fd42732e1fc2d`. PE AMD64; CLR directory size `0`. Runtime tidak menggunakan WPF, .NET, Electron atau WebView.

## Editor tugas di dalam notch

Tambah dan edit tugas sekarang berlangsung langsung pada panel TodoList, mengikuti referensi pengguna: judul, pengingat opsional, Cancel dan Save. Tidak membuat HWND editor tugas baru. Input mendukung Unicode, Tab antar kolom, Enter untuk menyimpan, Escape untuk batal, panah, Home/End, Backspace/Delete, seleksi dan Ctrl+A/C/X/V. Validasi ditampilkan pada panel yang sama. Kursor keluar tidak menutup formulir yang sedang diisi. Timer caret 500 ms dihentikan saat selesai atau pindah halaman; tidak menggunakan loop animasi terus-menerus.

Pengingat menerima HH:mm atau yyyy-MM-dd HH:mm. Jam yang sudah lewat dijadwalkan ke hari berikutnya. Data tugas tetap memakai JSON Luma yang sama; mengedit tidak membuat tugas duplikat. Pengaturan air tetap memakai dialog Win32.

[Pratinjau editor](luma-verification-7af62b5134314c74bca60732e1a2d3b8/ui/screenshots/tasks-inline.png). [Hasil input native](luma-verification-7af62b5134314c74bca60732e1a2d3b8/controls/native-controls-results.txt) mencakup judul Unicode, Tab, pengingat, Save, edit tugas yang sama, Cancel, selesai, pengaturan air dan Drink.

## Header yang mengikuti perubahan ukuran

Ikon baterai/charging dan jam digambar sebagai elemen bersama pada kondisi tertutup dan terbuka. Posisi dan ukurannya dihitung dari lebar notch yang sama dengan animasi bentuk. Ikon membesar dari radius 6 menjadi 7 px; jam dari 14 menjadi 15.5 px. Tanggal muncul bertahap pada ruang antara ikon dan jam, dengan clipping agar tidak menimpa jam. Pada geser halaman, posisi header tidak berganti. Saat ditutup, elemen yang sama kembali secara kontinu ke posisi awal.

Unit test memeriksa endpoint posisi, perubahan skala dan kontinuitas interpolasi. Snapshot membuka dan menutup tersedia bersama log UI.

## Penjadwalan gerakan

Versi sebelumnya memakai WM_TIMER 16 ms dan pemeriksaan leave pada tick 1 detik dengan delay 550 ms. Kini message pump menunggu high-resolution waitable timer 60 Hz atau pesan Windows. Deadline maju setiap 16.666667 ms; frame terlambat dilewati tanpa menumpuk antrean.

Buka 380 ms, tutup 300 ms dengan overshoot ringan sekitar 3%. Keluar selama 90 ms memulai penutupan pada frame berikutnya. Hover kembali saat menutup melanjutkan dari ukuran saat itu. Geser halaman 340 ms memakai quintic ease-out, clipping isi panel dan antrean tujuan terakhir untuk input cepat. Timer frame dibatalkan setelah animasi selesai.

| Pengukuran lokal | Hasil |
| --- | ---: |
| Jumlah frame | 326 |
| Interval median / p95 / maksimum | 16.612 / 18.949 / 20.736 ms |
| Cadence berdasarkan median interval | 60.2 fps |
| Waktu render p95 | 6.357 ms |
| Leave sampai mulai menutup | 104.95–108.43 ms |
| Lebar buka maksimum / target 420 | 428.0 px |
| Lebar tutup minimum / target 150 | 142.0 px |

Uji menjalankan tiga siklus hover, geser kiri/kanan dan tutup menggunakan pointer pada jendela uji, serta pembalikan saat menutup. Timestamp diambil setelah UpdateLayeredWindow pada UI thread: ini mengukur cadence pengiriman render, bukan menghitung frame yang benar-benar dipresentasikan monitor oleh DWM. [Ringkasan mentah](luma-motion-20261023-133337/motion-summary.json), [trace](luma-motion-20261023-133337/frame-trace.json), [harness](probe_motion.py).

## Pemakaian memori

Versi awal C#/WPF memuat CLR dan framework UI. Luma dikirim sebagai Rust native dengan Win32, GDI+, OLE drag/drop dan worker SMTC berbasis event. Jam/pengingat diperiksa satu kali per detik. Perubahan timeline media biasa tidak memaksa repaint notch yang diam. Sampul dikecilkan menjadi maksimum 256 px; data sampul berbagi Arc tanpa disalin setiap event.

| Aplikasi | Kondisi | Working set median (MiB) | Private bytes median (MiB) |
| --- | --- | ---: | ---: |
| Luma Rust | idle | 27.83 | 5.47 |
| Original Rust | idle | 14.54 | 70.38 |
| Luma Rust | music | 28.64 | 5.85 |
| Original Rust | music | 14.21 | 75.80 |

Metode: panel tertutup; folder data baru terisolasi; warmup 8 detik; lima sampel berjarak 0.5 detik; satu aplikasi pada satu waktu. Musik memakai pemutar lokal senyap 120 detik yang sama, di proses terpisah, setelah metadata/pause/seek/resume diverifikasi. Kedua notch bertindak sebagai pengontrol; memori pemutar tidak dihitung. Tidak ada pemangkasan working set oleh harness atau Luma.

Working set mencakup halaman shared yang resident; private bytes adalah memori committed privat, bukan private working set atau kolom Memory Task Manager. Working set referensi berfluktuasi cukup besar dalam sampel pendek. Angka dapat berubah menurut DPI, sampul, pemutar, driver dan beban sistem; pengukuran ini bukan uji kebocoran jangka panjang. [Semua sampel](luma-memory-20261023-133345/memory.json), [harness](benchmark_native.py).

## Pemeriksaan dan artefak

40 pemeriksaan lulus: 14 unit test Rust, 16 pemeriksaan UI/render/alur/transisi/persistensi, 6 pemeriksaan input nyata, dan 4 pemeriksaan SMTC. Media mencakup metadata, pause, seek dan resume. [Log UI](luma-verification-7af62b5134314c74bca60732e1a2d3b8/ui/ui-test-results.txt), [log SMTC](luma-verification-7af62b5134314c74bca60732e1a2d3b8/media/media-test-results.txt).

Nama, ikon executable/tray/installer, placeholder musik dan folder data baru memakai Luma. Ikon serta artwork dibuat menggunakan skill imagegen; hasil asli, ICO dan prompt lengkap tersedia di [assets/README.md](../assets/README.md). Aset akhir tertanam dalam executable. JSON prototipe lama dapat dimigrasi tanpa mengubah file asal.

Bukti MCP REA + Ghidra 12.1.4 tetap tersimpan pada [laporan analisis referensi](REVERSE_ENGINEERING.md). Binary asli tidak dimodifikasi. Luma adalah penulisan ulang independen dan belum diklaim identik 100%; batas kesamaan dan fitur yang belum diverifikasi tercatat di [README](../README.md).

## Paket final

LumaSetup.exe: 2,686,973 byte. SHA-256 `0b32a231dc95b21c91365e81e84c1b2e85716cd8fa8c20f8b17b25f9d76a125e`. Integritas archive lulus; EXE hasil ekstraksi identik dengan build yang diuji. Manifest: `dist/SHA256SUMS.txt`.

## Perbaikan 1.1.2: jam di tengah notch

Posisi jam tertutup kini menggunakan titik tengah notch dan alignment teks center, menggantikan offset kiri tetap. Saat membuka, titik tengah teks tetap diinterpolasi bersama header; ruang tanggal dihitung dari lebar jam yang diukur. Tampilan baterai dan animasi bounce tetap memakai mekanisme yang sama.

14 unit test dan 16 pemeriksaan UI lulus pada 1.1.2. Verifikasi piksel PNG tertutup menemukan pusat glyph jam di x=320.0, sama dengan pusat notch x=320.0 (selisih 0.0 px, skala 1.0). Data lokal: `analysis/luma-clock-center-1ce7fe9baeb74d16b0c7ef68a2dacc92/center-verification.json`. Pengukuran RAM dan cadence di bagian sebelumnya berasal dari build 1.1.1.

EXE 1.1.2: 870,400 byte, SHA-256 `273aff8384468e3699be243b5038031dac4c824022d9bd971ef31fe2533f40da`.

## Tata letak 1.2.0

Panel kini memakai satu permukaan tanpa kartu besar. Sampul dan metadata musik sejajar, timer fokus di tengah, progres air berupa garis, serta daftar tugas memakai pemisah tipis. Header menampilkan identitas Luma dan nama halaman; navigasi mempertahankan panah samping dan titik kecil di bawah. Tinggi terbuka 164 px, lebar normal tetap 420 px, dan ukuran tertutup tetap 150 × 30 px. Header baterai/jam serta editor tugas di dalam notch tetap dipertahankan.

Kontrol musik memakai bentuk vektor: play/pause dalam lingkaran netral berdiameter 34 px, previous/next setinggi 12 px dengan area klik 36 × 34 px. Ketiga kontrol berbagi garis tengah dan berjarak sama. Seek dan area kliknya memakai konstanta posisi yang sama dengan renderer.

41 pemeriksaan lulus: 14 unit test, 16 pemeriksaan UI/alur, 7 pemeriksaan kontrol, dan 4 pemeriksaan SMTC. Setiap folder data uji memiliki mutex sendiri dan harness memilih jendela berdasarkan PID. Mode input sintetis tidak menangkap pointer serta mengabaikan overlay sistem agar perubahan bahasa/volume/daya tidak mengganti halaman selama uji kontrol. Pemakaian normal tetap menerima overlay tersebut.

Pengukuran gerakan final: 326 frame, interval median 16.658 ms (60.03 fps), p95 18.519 ms, maksimum 23.966 ms; waktu render p95 7.046 ms. Leave sampai mulai menutup 108.57–113.01 ms. Overshoot buka 428.0 px dan minimum tutup 141.99 px; pembalikan penutupan lulus. Pengukuran ini memakai metode pengiriman render yang dijelaskan sebelumnya, bukan hitungan frame monitor. RAM pada bagian sebelumnya merupakan pengukuran 1.1.1 dan tidak diukur ulang untuk perubahan tata letak ini.

Bukti lokal: `analysis/luma-verification-f5e14a403cfd4973a49090c3a870d9f7`; lokasi trace gerakan terbaru dicatat dalam `analysis/luma-latest-motion.txt`.

EXE 1.2.0: 871,936 byte, SHA-256 `634440db936104eccca092fe32d26ba80f13b13aac93310c9a71a036f77d97fc`.
Installer 1.2.0: 2,688,060 byte, SHA-256 `514d77c43976e342fe091b96ead8e26bf956a2c002764b64f7691792d8123269`. Integritas archive lulus dan executable hasil ekstraksi identik dengan executable yang diuji.

## Clipboard, capture dan hover 1.3.0

Dua halaman ditambahkan setelah Tasks, dengan navigasi tujuh titik yang tetap memakai gaya sebelumnya. Clipboard mendengarkan WM_CLIPBOARDUPDATE melalui AddClipboardFormatListener, bukan polling. Worker membaca teks Unicode/URL, PNG, DIB atau DIBV5 dan mengompresi gambar di luar UI thread. Klik baris menyalin kembali teks atau PNG + DIBV5. Index lokal menyimpan maksimal 100 entri; 25 pin dipertahankan saat Clear atau kedaluwarsa otomatis. Default retensi 7 hari, dengan pilihan 1 jam, 1 hari, 7 hari, 30 hari dan off. Pause menghentikan penerimaan entri baru. Format monitor-exclusion dan clipboard-history opt-out dihormati. Hanya tiga thumbnail maksimal 256 px yang di-cache; gambar penuh berada di disk.

Capture memakai selektor area Win32 di virtual desktop dan GDI untuk mengambil piksel. PNG disimpan di Pictures/Luma, MP4 H.264 di Videos/Luma melalui Media Foundation; folder mengikuti Known Folders Windows. Perekaman screen-only, target 30 fps, maksimal 1920 × 1080 dengan rasio dipertahankan dan dimensi genap. Tidak ada FFmpeg atau runtime tambahan. Selector dapat dibatalkan dengan Escape/klik kanan. Notch dikecualikan dari capture, dengan dukungan penuh WDA_EXCLUDEFROMCAPTURE pada Windows 10 2004+. Stop tersedia dari notch, tray atau hotkey Ctrl+Shift+R saat tersedia; keluar aplikasi menunggu finalisasi MP4. Bagian rekaman yang sudah dapat difinalisasi tetap disimpan bila capture terputus. Rekaman yang gagal difinalisasi tidak dihapus otomatis.

Titik merah dan durasi tampil pada header terbuka/tertutup. Mode minimal mempertahankan tinggi 30 px selama merekam. Notch tetap tersedia ketika merekam aplikasi fullscreen. Screenshot dan encoding berjalan pada worker; capture diserialkan agar operasi baru tidak memulai sesi kedua. Hover tombol memakai ease-out 140 ms hingga 1.05×, lalu kembali halus; geometri klik stabil. Ikon musik dan panah mengikuti skala yang sama. Tidak mempertahankan timer frame sesudah hover selesai.

Pengujian final: **66 pemeriksaan lulus** (21 unit, 21 UI/render/alur, 16 kontrol native, 4 capture/encoder/decoder dan 4 SMTC). Uji kontrol mencakup pin, retensi, pause/resume, hapus/Clear yang mempertahankan pin, cancel seleksi, dimensi screenshot area/full screen, Stop MP4 melalui notch, handler hotkey saat tertutup, serta finalisasi saat keluar. Indikator merah diperiksa pada PNG terbuka, tertutup dan minimal: masing-masing 36, 15 dan 15 piksel merah.

Enam pemeriksaan clipboard native juga lulus pada pengujian terpisah: Unicode, URL, replay PNG/DIBV5, dua format opt-out, dan registrasi listener (`analysis/luma-features-00727bc2dfaa48d3a504e3efefe02406/clipboard-check`). Pada putaran final pemeriksaan clipboard tersebut dilewati karena format clipboard aktif tidak dapat dipertahankan seluruhnya; harness tidak mengubah clipboard pada kondisi ini. Data clipboard pengguna tidak dicetak atau dimasukkan ke repository.

Bukti final: `analysis/luma-verification-a0b22e8f83fb4262869d6d3a5eed5766`. MP4 fixture warna merah/biru berhasil dikodekan dan didekode dengan orientasi benar, serta seluruh 15 frame terbaca; rekaman area desktop nyata juga berhasil dihentikan, difinalisasi dan didekode.

Gerakan: 324 frame; interval median **16.640 ms / 60.09 fps**, p95 19.152 ms, maksimum 40.904 ms, waktu render p95 8.173 ms. Leave sampai mulai menutup 108.40–113.26 ms; lebar overshoot 428.0 px dan minimum tutup 141.99 px. Ada satu interval lebih panjang; angka ini tetap merupakan cadence pengiriman render, bukan jaminan presentasi monitor. Data: `analysis/luma-motion-20261023-155402`.

RAM idle 1.3.0: working set median **28.52 MiB**, private bytes **5.64 MiB**, lima sampel CPU 0.0%. Metode: notch tertutup, profil terisolasi dengan riwayat kosong, listener clipboard aktif, tanpa rekaman, warmup 8 detik, lima sampel berjarak 0.5 detik, tanpa trimming working set. Tidak mewakili memori saat encoding atau menyimpan banyak clipboard teks/gambar. Data: `analysis/luma-idle-1.3.0-20261023-155556`.

EXE 1.3.0: 992,256 byte, SHA-256 `bd4f95fb2294918f820dcaaf4826e1777ec8d6ebb32b46457ca4dca9f94e3be3`.
Installer 1.3.0: 2,732,999 byte, SHA-256 `c85faf816f9cced4f9125fa50449f37799882a0071aa655995d76cc81d76ef80`. Archive lulus dan payload hasil ekstraksi sama persis dengan EXE yang diuji. Pembuatan installer kini memakai folder staging unik agar kegagalan pembaruan resource tidak menimpa installer terakhir yang berhasil.

## Mode garis saat browser aktif 1.3.1

Notch tertutup otomatis menjadi 112 × 5 px saat jendela browser aktif, dengan transisi 240 ms dari ukuran sebelumnya. Hover tetap membuka panel 420 × 164 px; leave menggunakan delay dan bounce yang sama, kemudian kembali ke garis. Beralih ke aplikasi lain memulihkan ukuran tertutup 150 × 30 px. Preferensi minimal manual tetap terpisah dan tidak ditulis ulang oleh konteks browser. Selama merekam, indikator merah/durasi mempertahankan tinggi 30 px. Browser fullscreen tetap menyediakan target hover, sementara perilaku menyembunyikan notch pada aplikasi fullscreen lainnya dipertahankan.

Deteksi memakai event EVENT_SYSTEM_FOREGROUND dengan SetWinEventHook out-of-context/skip-own-process. Callback hanya mengantrekan pesan ke UI thread; executable diperiksa lewat QueryFullProcessImageNameW dengan akses query terbatas. Hasil di-cache berdasarkan HWND/PID, dengan fallback pada tick yang sudah tersedia. Browser yang dikenali meliputi Chrome, Edge, Firefox, Brave, Opera, Vivaldi, Chromium dan beberapa varian. Kelas Chromium saja tidak cukup untuk menganggap Codex/VS Code sebagai browser. Tidak membaca judul, isi tab, URL atau halaman. Fokus pada jendela Luma sendiri mempertahankan konteks aplikasi sebelumnya, sehingga interaksi notch tidak mematikan mode browser.

Animasi penutupan ke garis membatasi tinggi minimum 2 px selama bounce, sehingga bentuk dan area hover tidak menjadi nol/negatif. Seluruh frame timer tetap berhenti setelah animasi selesai.

**87 pemeriksaan lulus**: 25 unit, 25 UI/render/alur, 16 kontrol native, 7 pengujian foreground browser, 6 clipboard native, 4 capture/codec dan 4 SMTC. Harness foreground menjalankan fixture miliknya sendiri dengan identitas executable Chrome/Firefox serta non-browser, menerima event foreground asli, dan memeriksa target hit-test garis, hover, perpindahan aplikasi, fullscreen dan preferensi tersimpan. Hasil final: `analysis/luma-verification-985fcf5007d34a80876dc403b7cb3cf7`. Snapshot `browser-line.png` dan `browser-hover.png` terdapat di subfolder UI; trace foreground ada di subfolder browser.

Baseline gerakan normal: 327 frame, median 16.671 ms (**59.98 fps**), p95 19.344 ms, maksimum 27.109 ms, waktu render p95 8.264 ms. Leave sampai mulai menutup 108.15–114.48 ms. Dalam baseline ini observer browser dimatikan dengan flag harness agar target tertutup tetap 150 × 30; perilaku browser diperiksa terpisah oleh tujuh uji foreground. Data: `analysis/luma-motion-20261023-174059`. RAM 28.52 MiB yang tercatat di bagian sebelumnya berasal dari 1.3.0 dan tidak diukur ulang untuk perubahan fokus ini.

EXE 1.3.1: 998,912 byte, SHA-256 `4b52c89a62dbaf2072bebd965690a1ce22fe763e61528867c617c315f6fbc840`.
Installer 1.3.1: 2,736,035 byte, SHA-256 `3a3c5cda38c9ccb692402636487b2a5701fcde10ba15b176004377d4048353eb`. Archive lulus dan executable hasil ekstraksi identik dengan build yang diuji.

## Penyaringan notifikasi jaringan 1.3.2

Penyebab popup Connected berulang adalah handler WM_NETWORK yang langsung menampilkan overlay untuk setiap NotifyIpInterfaceChange, tanpa menyimpan status sebelumnya. Event perubahan parameter adaptor/IP tidak selalu berarti koneksi baru. Status sekarang dibaca ulang dari profil koneksi aktif, dicatat sebagai baseline saat startup tanpa popup, dan dibandingkan dengan status sebelumnya. LocalAccess, captive portal dan InternetAccess dianggap sama-sama tersambung untuk notifikasi sambung/putus; perubahan validasi internet tidak menampilkan Connected baru. Perilaku profil jaringan dan frekuensi event dijelaskan pada [NetworkInformation Microsoft](https://learn.microsoft.com/en-us/uwp/api/windows.networking.connectivity.networkinformation).

Event yang datang beruntun digabungkan melalui timer satu kali; kandidat perubahan harus stabil 1.5 detik sebelum menampilkan satu notifikasi. Event baru tidak terus menggeser deadline. Hasil query yang gagal/unknown tidak dianggap sebagai Disconnected. Timer dibatalkan ketika status sama, baseline terbentuk, query gagal, atau perubahan selesai; tidak ada tambahan polling jaringan saat idle.

Enam regression test baru lulus: 100 pembaruan ketika tetap tersambung tidak memicu notifikasi, baseline unknown tetap senyap, putus/sambung stabil masing-masing hanya memberi satu notifikasi, gangguan singkat diabaikan, query gagal tidak menjadi putus, dan perubahan level validasi internet tidak dianggap sebagai sambungan baru. Skenario putus/sambung diuji dengan state sintetis; pengujian tidak mematikan adaptor atau mengubah koneksi pengguna.

**87 pemeriksaan final lulus**: 31 unit, 25 UI/render/alur, 16 kontrol native, 7 foreground browser, 4 capture/codec dan 4 SMTC. Enam pemeriksaan clipboard native dilewati pada putaran ini karena format clipboard aktif tidak dapat dipertahankan dengan aman; hasil clipboard dari versi sebelumnya tetap terdokumentasi. Bukti final: `analysis/luma-verification-84bab27c07524fb5875515c4b922ee83`. Tidak mengukur ulang RAM/cadence untuk perubahan handler jaringan ini.

EXE 1.3.2: 999,936 byte, SHA-256 `f23f24cfbd5cd889f93073d5a5152ecb0514ec180814b565fb7cc2d14db7c037`.
Installer 1.3.2: 2,736,596 byte, SHA-256 `3b21198fe31bcc4f02331637e07c461bd67bf582bb60ce21d6f1b5869a929a3f`. Archive lulus; payload executable hasil ekstraksi identik dengan build yang diuji.

## 1.3.3 — USB and drive notifications

Added WM_DEVICECHANGE handling and a scoped GUID_DEVINTERFACE_USB_DEVICE registration. Volume broadcasts show drive letters; USB interface events show a generic USB status. A 900 ms burst window combines notifications and per-identifier state suppresses duplicates. No device polling or startup enumeration is used. Device identifiers stay in memory with a bounded cache. Query/remove messages are acknowledged without blocking device removal. Existing overlay suppression during editing/capture remains applicable.

Validation: 36 Rust tests passed, including five device tests for native volume/USB payloads, duplicate events, reconnects, coalescing and short flaps. Existing 25 UI, 16 controls, 7 browser, 4 capture and 4 media checks passed (92 total). Clipboard integration skipped because the current clipboard could not be safely preserved. The final build additionally acknowledges WM_DEVICECHANGE with TRUE. Physical USB insertion/removal has not been tested in this session.

## 1.3.4 — Animated notifications

All show_peek notifications now morph from the current rendered notch size to 360×60 over 380 ms using the existing restrained bounce. Timeout retains the notification while the shape contracts over 300 ms, then clears it. Contents fade and move slightly; corners interpolate continuously through the notification height. Incoming notifications and hover take over from the current animated size. Frame timer stops after each transition.

Validation: 36 unit tests, 26 UI checks (including notification entry/interruption/dismissal/hover), 16 native controls, 7 browser checks, 4 capture and 4 SMTC checks passed. Clipboard integration safely skipped to preserve the existing clipboard. Rendered notification-opening image inspected. Artifacts: analysis/luma-verification-3d5a07821d6f4964bd1cb0c47848aae1. No new presented-frame-rate claim is made.

## 1.3.5 — Idle oval eyes

Replaced the previous static idle eye decoration with an occasional centered pair of oval eyes that replaces the closed clock/header through a fade. First appearance follows 20 seconds of eligible closed state; each seven-second cycle looks right, left, centers, blinks and double-blinks. Subsequent gaps vary from 22–36 seconds. Hover and notifications interrupt immediately. Disabled for browser/manual compact mode, fullscreen, capture/recording and dialogs. Existing Luma Mascot preference controls the feature. Scheduling uses the existing one-second tick; the frame clock runs only during the eye cycle and stops afterward.

Validation: 38 unit tests, 27 UI checks, 16 native controls, 7 browser, 4 capture and 4 SMTC checks passed. Clipboard integration safely skipped to preserve existing contents. Eye look/blink screenshots visually inspected. Artifacts: analysis/luma-verification-1398750608cf4456a177a4baa9ad92c1.

## Installer visual refresh (application 1.3.5)

Added a generated portrait mascot illustration, custom Luma branding on welcome/completion sidebars, a dark Windows 11 wizard style, app icon in the step header, and concise welcome/completion instructions. Kept the application version at 1.3.5 because this changes only installer presentation. Illustration prompt and original are preserved under assets/luma-setup-*; generated with the imagegen skill in built-in mode.

Validation: Inno Setup 6.7 compiled successfully, archive integrity passed, and the extracted app SHA256 matched dist/Luma/Luma.exe. Welcome page rendered and inspected using PrintWindow; preview at analysis/setup-preview/welcome-window.png. Preview was cancelled without installing. Application regression suite was not repeated for this installer-only change.

## 1.3.6 — Settings window and Start Menu launcher

Added a native Luma Settings window with startup, idle eyes, minimal notch, network/USB notification toggles, water reminders, clipboard history and retention. Save applies/persists preferences; closing without saving discards drafts. Existing tray controls remain available, and the tray now also has Settings. Network/device monitors continue updating while their notifications are disabled so re-enabling does not replay stale events. Existing state files default both new notification preferences to enabled.

The installer creates a Luma Settings Start Menu shortcut targeting Luma.exe --settings. Cold launch starts Luma with Settings open. When Luma is running, the launcher identifies the matching data-profile window through a named window property and forwards a settings message, with foreground permission granted to that process. Repeated activation restores the same settings window; profile isolation is preserved. A Start Menu shortcut was also created for the current workspace build at the user's Programs/Luma Settings.lnk.

Validation: 108 checks passed: 38 unit, 27 UI, 16 native controls, 7 browser, 6 settings, 6 clipboard, 4 capture and 4 SMTC. Settings integration covers cold launch, save persistence, instance/window reuse, unsaved close, profile isolation and restart. Its native window was visually inspected via PrintWindow. Artifacts: analysis/luma-verification-9d3a2efd415545799d416cb026fc0393. Installer archive integrity and packaged executable hash matched; compiled installer script contains the Start Menu shortcut with --settings. No full installation was needed for this verification.

## 1.4.0 — Context-aware notch

Added an optional activity worker and context cards using the existing animated notification shape. New external clipboard entries show text/link previews or image thumbnails and open Clipboard History on click. Luma replay is excluded from its own change listener; existing exclusion/opt-out formats still apply. Context previews yield to editors, capture, recording, and game mode.

Input audio sessions are enumerated through WASAPI every two seconds on a COM worker. Active sessions show the source process and the selected device's mute state. Known calling applications receive a meeting label; arbitrary microphone users including browsers receive a generic microphone label. Mute/unmute commands revalidate the active input endpoint before changing IAudioEndpointVolume. No audio client, audio sample capture, microphone recording, or automatic mute change is introduced. Device-level mute does not override a meeting application's separate internal mute. The UI command transport was tested with a mock endpoint; a live external meeting/microphone mute was not exercised in this session.

Download detection observes metadata for .crdownload/.part/.download files in the system Downloads directory, shallow and bounded. A Windows directory change handle avoids rescanning quiet directories; active files are checked for size/mtime changes. Existing partial files form a silent baseline, growth updates the displayed temporary-file size and activity marker, inactive files show waiting, and a verified final-file rename announces completion. Cancellation does not announce success. No network-total estimate or percentage is fabricated. Downloads to other folders, preallocation-specific transfer accounting and applications without these partial files are outside this detector's coverage.

Game mode combines foreground process/path heuristics (common games, Steam installation path, Unity/Unreal player classes) and Windows D3D fullscreen notification state. It preserves a hoverable minimal notch and suppresses notification expansion while gaming; recording remains visible. Detection does not enumerate or inject into games and is not exhaustive. A single Context-aware checkbox in Settings disables these features. Automatic changes preserve the saved manual minimal preference.

Validation: full suite passed 119 checks: 41 unit, 28 UI, 16 native controls, 9 browser/game, 6 settings, 6 clipboard, 4 capture, 5 directory/activity integration and 4 SMTC. Artifacts: analysis/luma-verification-93384b8e700e4b769cab09f80e24ed83. After refinements for stale downloads, aggregate waiting state, clipboard suppression during capture/game, and diagnostic mute command transport, final unit/UI/activity checks were rerun successfully; final artifacts at analysis/luma-context-final-ddd45b6386dd49aa96c0cba1036641dd. Context cards and Settings images were visually inspected. Installer integrity and extracted executable hash matched the final build.

A live 1.4.0 process with context enabled, no screen recording, eight-second warmup and five half-second samples measured median working set 31.29 MiB, private bytes 6.64 MiB; CPU samples were all 0.0%. No working-set trimming. This is a short machine-specific sample, not a claim about active meetings/downloads/recording. Raw report: analysis/luma-context-memory.json. Current app remains native Rust without an additional browser/runtime dependency.

## 1.4.1 — Meeting card no longer stays expanded

Fixed the microphone card's rolling timeout: context reconciliation previously renewed its deadline every tick while a capture session existed. A per-device/application notice gate now announces a new session for four seconds, independent of recurring polls or mute updates. Once expired/dismissed, the same session stays quiet. Hovering the collapsed notch reopens microphone controls; leaving starts the existing 90 ms leave delay and animated close. Opening the main notch dismisses any remaining introductory announcement. A small mint/red indicator reflects the active/muted device in the normal collapsed notch, with snapshot-driven redraw when mic state changes. Idle eyes yield during an active microphone session.

Validation: 122 checks passed (43 unit, 29 UI, 16 native controls, 9 browser/game, 6 settings, 6 clipboard, 4 capture, 5 activity, 4 media). New regressions cover an hour-long unchanged session, recurring mute changes without deadline renewal, dismissal followed by hover, and a genuinely new session. UI regressions confirm collapse, no immediate reopening, working mute control after hover, and quick close on leave. Full artifacts: analysis/luma-verification-4441965a764d4b9c88d342b6674c4fbe. After the final indicator refresh/navigation dismissal refinements, all 29 UI checks passed again at analysis/luma-mic-fix-cdb01c333b4b4a95b7ea977f14d5b201. Installer integrity and extracted executable hash matched. No live microphone mute was changed during verification; the user's Zoom session was left alone. Final 1.4.1 is running from dist/Luma/Luma.exe.

## 1.5.0 — Quick Launcher and Command Palette

Added a native 560×272 palette inside the existing notch host, animated on open/close. Alt+Space is registered with MOD_NOREPEAT; Ctrl+Alt+Space is the fallback when registration conflicts. The active shortcut is shown in Settings and the tray menu. Tray and --launcher activation reuse the matching data-profile instance. Global hotkeys are skipped for synthetic profiles. Pointer leave preserves a search session; Escape/toggle closes with focus restoration, and switching to another application closes the palette. Open task drafts and capture selection are preserved rather than discarded. Ongoing recording retains a duration/record indicator.

A lazy worker catalogs per-user/common Start Menu shortcuts and Windows AppsFolder entries, including packaged applications. File-name search covers Desktop/Documents/Downloads, up to five nested levels, 20,000 metadata entries, 160 candidates and a 700 ms scan budget; hidden/reparse/development cache folders are skipped. Partial results are labelled. Queries are generation-tagged/cancelled so stale results cannot replace current input. No document contents or search queries are sent to an external service.

The input supports Unicode, selection, caret scrolling, clipboard editing, arrow/Tab selection, Enter execution, Ctrl+D pinning and Esc. Prefix > filters the supported Luma commands; / filters files. Supported commands cover Settings, clipboard, task creation, focus toggle, area/full screenshot, Downloads and stop recording. Websites accept HTTP(S) or domain input. Up to 24 app/file/website/command favorites persist through an atomic launcher.json replacement. File/application/website activation delegates to Windows ShellExecuteEx with no interpolated shell command or extra runtime, and a missing target reports an inline error. Existing navigation dots/pages are unchanged.

Validation: 131 checks passed: 45 unit, 32 UI, 16 native controls, 9 browser/game, 6 settings, 4 native launcher, 4 capture, 5 activity, 6 launcher worker/catalog and 4 SMTC. The six native clipboard tests safely skipped because the existing clipboard formats could not be preserved. Launcher checks cover a Unicode file, fuzzy matching, filtering, query replacement, AppsFolder enumeration, pins across restart, single-instance activation, hotkey message handling, typing after pointer leave, inline failure and execution of the owned Settings command. No external application or website was launched by these tests. Palette screenshots were visually inspected. Artifacts: analysis/luma-verification-e75ac94957614c26bc43855f4bac06b3.

The final installer passed archive integrity and its extracted executable matched the tested binary. The live profile registered Alt + Space successfully and the --launcher request opened the running instance. A short live measurement after one palette open/close measured median working set 42.21 MiB and private bytes 8.81 MiB, with five CPU samples at 0.0%. Context detection was enabled; this machine-specific sample is not a fresh-start or recording benchmark. Report: analysis/luma-launcher-memory.json. The catalog worker is created only after the first launcher activation.

## 1.6.0 — Inline Settings and feature selection

Settings now renders inside the existing layered notch, morphing to 600 × 286 logical pixels with the same opening/closing bounce and high-resolution frame clock. The existing 640 × 300 backing surface is reused. General, Features, Context and Clipboard tabs replace the separate native Settings window. Open with the notch gear, tray, Start Menu Luma Settings, `--settings`, or launcher `>settings`. Existing profile-specific single-instance routing is preserved. Settings stays open while editing, stops its animation timer at rest, supports mouse and keyboard, and discards the draft on Close/Escape. Save copies preferences without overwriting task, water or shelf changes since opening. Closing returns focus to the preceding application when available.

Seven stable page IDs can be enabled independently; Quick Launcher has its own switch. Navigation dots, arrows and swipes use the enabled page list. With every page disabled, a small home view retains the Settings gear. Disabled Music stops its media worker, Focus pauses, Water/Task reminders stop, File Shelf rejects additions and Clipboard stops collecting new copies while preserving its history preference and saved entries. Launcher commands and tray entries respect disabled features; its global hotkey is released when disabled. Capture must finish recording before it can be disabled; Stop remains available. Existing profiles default to all features enabled.

Clipboard previews, meeting microphone, download detection and game minimal mode have separate context switches. Microphone/download worker operations stop independently when disabled. Re-enabling download detection establishes a silent baseline. Saving unrelated preferences preserves an active context session instead of restarting detection. Native clipboard retention and history collection controls remain available inside Settings.

Validation: 139 distinct checks passed across the full suite and final targeted reruns: 47 unit, 36 UI, 16 native controls, 9 browser/game, 7 Settings IPC/input/persistence, 4 native launcher, 4 capture, 6 activity, 6 launcher catalog/worker and 4 SMTC. Native clipboard round trips safely skipped because existing formats could not be preserved. New checks cover old-profile defaults, preserving live data, all pages disabled, circular navigation over non-adjacent page IDs, independent context/launcher switches, unrelated saves preserving context, feature suppression, keyboard controls and restart persistence. Settings tab renders were visually inspected. Full-suite artifacts: `analysis/luma-verification-115780a6c6a442d7ad2a8bad726adf68`. Final unit/UI/Settings/activity checks after context-preservation refinements: `analysis/luma-inline-settings-final-09a4a830d50243148794db31bd97678e`. Installer archive integrity passed and its extracted executable SHA-256 matches the portable build. No microphone mute or user startup preference was changed by these tests.

## 1.6.1 — Vertical clock/eyes transition

Replaced the idle mascot's fading black overlay with two adjacent, opaque rows moving inside the existing notch clip. The clock/status row scrolls upward while the eyes enter from below; on return, the eyes scroll down and the clock re-enters from above. Both directions use a 380 ms smoothstep curve and a constant 30 px row separation. Looking and blinking remain unchanged. Hover, context, recording and minimal-mode eligibility retain their existing priorities, and the frame timer still stops after the mascot cycle. No additional surface, worker or dependency was added.

Validation: 48 unit and 36 UI checks passed. The new motion regression verifies adjacent row spacing, monotonic movement, symmetric directions and exact settled positions. Rendered midpoint/held-eye snapshots were visually inspected; UI checks still cover hover interruption and frame-timer shutdown. Artifacts: `analysis/luma-eye-roll-34d7ae856e664a37820de80dcd18be61`. Installer archive integrity passed and the extracted executable hash matches the tested portable binary.

## 1.6.2 — Animated playback visualizer

Replaced the static five-bar music indicators with smoothly varying independent heights in both the collapsed notch and expanded header. A monotonic application clock keeps their phase continuous through media metadata updates. This is a playback-state animation, not an audio frequency measurement; it does not capture audio, add workers, or introduce dependencies. The visualizer keeps the existing 60 Hz frame clock active only while its playing indicator is visible. It stops requesting frames on pause or suppression by minimal mode, microphone/context overlays, recording, capture, launcher, fullscreen or disabled Music; other animations retain their own activity checks. Eye cycles roll the music/status row with the clock. Fullscreen restoration resumes rendering when the indicator becomes visible again. The Settings header positions the bars at its right edge to avoid the clock.

Validation: 50 unit and 38 UI checks passed. New checks verify bounded, smooth, independent bar movement including long uptime; active playback rendering, pause shutdown, collapsed/expanded presentation, visibility suppression and resumption. Two animation-phase renders and the collapsed indicator were visually inspected. Artifacts: `analysis/luma-visualizer-807ad73a7309444fbcf706313de7cdc5`. Installer archive integrity passed; its extracted executable SHA-256 matches the tested portable binary.

## 1.6.3 — Shelf picker hover recovery

Reproduced the reported stuck-expanded notch with the 1.6.2 executable and the real native Shelf file dialog (`analysis/luma-shelf-repro`). The file dialog's nested modal loop consumes one-shot mouse-leave tracking while the outer App borrow is held, leaving the old hover latch set after cancellation. All picker return paths now clear stale press/drag/button-hover state, reconcile the actual cursor with the notch, cancel the old leave tracking and re-arm it when the cursor remains over Luma. Returning outside schedules the existing 90 ms leave delay and animated close; returning inside retains normal hover. Success, Cancel, Escape, window close and setup errors share this cleanup path. The regression harness operates only owned test windows and checks an automatic collapse before the next hover, then another successful hover/leave cycle.

Validation: 50 unit, 39 UI and 3 real native picker regressions passed. The native probe verifies X/window close, Cancel and Escape, including automatic collapse before another pointer movement and a subsequent working hover/leave cycle. UI checks also cover stale press/drag cleanup and preserving an inside hover. Artifacts: `analysis/luma-shelf-fix-39bb39dc243f4d80a075968c00a742a2`. The new regression probe is included in `test.ps1`. Installer archive integrity and extracted executable SHA-256 matched the tested portable build.

## 1.6.4 — Clock and visualizer spacing

Music bars now use one shared header layout instead of separate collapsed/expanded coordinate paths. They occupy a slot at the current notch's right edge, with at least 10 logical pixels reserved beyond the measured right edge of the clock. Frames too narrow for both omit the bars. This applies consistently during Settings expansion, contraction and bounce, and also avoids the separate collapsed coordinates during narrow closing frames. The clock and visualizer continue animating without drawing over each other.

Validation: 51 unit and 40 UI checks passed. Geometry coverage spans widths 120–620, regular/minimal/lyrics header modes and multiple clock widths. The Settings playback regression measures every HH:mm value at each sampled font size, checks spacing at six transition/bounce widths and saves rendered snapshots. Full and narrow Settings playback renders were visually inspected. Artifacts: `analysis/luma-header-spacing-42fe7127939d4ef78b57316ac45387b1`. Installer archive integrity and extracted executable SHA-256 matched the tested portable build.

## 1.6.5 — Larger Settings button

Increased the notch Settings gear from an 11 px glyph to 20 px and its hit area from 30 × 20 to 44 × 28 logical pixels. The gear retains the existing subtle hover zoom, with the page dots unchanged. Reserved the Capture footer's right-hand space so status text does not run under the larger button. Existing 40 UI checks passed; Music, Clipboard and Capture renders were visually inspected. Artifacts: `analysis/luma-settings-button-9fc4259bce374d59aaa15e15914ba8d9`. Installer archive integrity and extracted executable SHA-256 matched the tested portable build.

## 1.7.0 — Inline Water preferences, installer updates and YouTube lyrics

Water Settings now replaces the Water page's contents with four editable fields inside the existing 420 × 164 notch. Bottle/goal/hour validation, Tab/Enter/Escape, selection, Save/Cancel and a two-click inline reset retain the original preferences and water log semantics. Editing holds the notch open and suppresses navigation, context overlays and conflicting settings/launcher sessions. The old native Water editor window was removed; Shelf's native picker and hover recovery remain. The top-left header now displays only the word Luma, and the empty Shelf no longer displays the brand logo.

The installer uses new Luma welcome/ready/finish copy and retains the stable production AppId. It checks the registered per-user DisplayVersion in both registry views, distinguishes Update, Reinstall and Install older version, displays both versions and changes the ready-page button accordingly. Existing install directory and selected tasks are reused. App files are replaced in place; updates do not invoke the data-removal uninstall path. The separate installer regression compiles the same script with a private AppId, removes user shortcut/startup/launch side effects, installs 1.6.5, upgrades to 1.7.0 without a directory override, reinstalls, tests an older package and uninstalls the fixture. It verifies retained files/preferences, previous directory/tasks, registered versions, captions and executable bytes.

Lyrics lookup previously sent the complete YouTube video title with the publisher channel as artist. Search now normalizes known promotional labels, derives artist/title candidates while preserving version/subtitle text, falls back across bounded sequential queries and ranks records using title, artist and duration. Empty synced lyrics fall back to readable plain lyrics; plain text has no seek hit targets. Retry remains inside the lyrics panel. A lazy single lookup worker has cancellation, stale-result guards, a bounded success cache, timeouts and provider cooldown; HTTP failures and unavailable results have distinct statuses. Playback controls no longer wait for lyrics HTTP requests.

Validation: 57 Rust unit tests and 41 UI checks passed, plus the full native controls, Shelf, browser/game, Settings, launcher, capture, context and SMTC regression suite. Clipboard integration was safely skipped because an existing clipboard format could not be preserved. The inline Water render was visually inspected. A live LRCLIB lookup resolved timed lyrics for the supplied example, Naykilla MMG, using the official-video title and publisher metadata; no current live user SMTC session was present during the initial metadata inspection. Four installer scenarios passed in isolation. Artifacts: `analysis/luma-verification-e024085f0515486390ab22fd24c48f6b`, `analysis/luma-lyrics-live`, `analysis/luma-installer-verification-final`.

## 1.8.0 — Reactive activity expressions

Added 15 short vector expression sequences for charger insertion, crossing below 20% battery, reaching full charge, Wi-Fi disconnect/reconnect, Bluetooth connection, output mute, playback start/track change, successful screenshot, copied text/link, download completion, focus timer completion, session lock/unlock and sustained CPU load. Happy eyes morph into smile arches; Curious looks toward a Bluetooth/check badge; Excited/Awake enlarge and blink; Groovy uses a synthetic 1.8 Hz movement with no audio capture. Notification expressions share the existing morphing notch surface. The collapsed clock rolls out/in using the existing vertical presentation. Expressions stop their 60 Hz timer on completion, yield to interaction and editing, and stay suppressed during gaming, screen recording and minimal idle mode. Notifications can still show their expression while the browser's idle notch remains a line.

The bounded engine retains at most one active and one pending expression, with an eight-second pending TTL, per-expression cooldown and priority. CPU uses GetSystemTimes on the existing one-second application tick, sampled every five seconds: at least 90% for 20 seconds, recovery below 75% to re-arm, and a two-minute expression cooldown. No CPU load is generated and no permanent CPU worker is created. Battery events use threshold edges and ignore unknown/no-battery readings. Wi-Fi gets its own debounced WLAN-profile baseline instead of inferring Wi-Fi state from Ethernet connectivity. Bluetooth uses a paired-device AEP watcher for Classic/LE connection metadata, with a silent initial enumeration, bounded in-memory identifiers and event coalescing. It does not pair devices or read their content. The native test initially used an insufficient five-second baseline timeout; the corrected test allows the Windows provider's initial enumeration window and passes on this machine.

Activity expressions are independently configurable in General (alongside Idle eyes), saved to the existing profile with backwards-compatible defaults, and follow the Context-aware master switch plus related feature/notification switches. Session notifications register for the application's session. Lock stores a closed-eye state and suspends animation; unlock triggers Wake. Windows reports WTS_SESSION_LOCK after the session has locked, so a pre-lock animation is not guaranteed visible beneath the secure desktop. Luma does not intercept or delay Win+L or change the user's lock state. Lock/unlock routes were exercised synthetically; physical charger/battery/Wi-Fi/Bluetooth changes were not forced during testing.

Validation: 62 unit tests, 45 UI checks, the full native controls/Shelf/browser/game/Settings/launcher/clipboard/capture/context/SMTC suite, advancing native CPU counters and a real Bluetooth watcher's silent initial enumeration passed. The new Settings switch was toggled and verified through save/restart in an additional native probe. All 15 expression renders and the charging notification were visually inspected. The 1.8.0 installer passed clean install, upgrade, reinstall and older-version fixture scenarios. Artifacts: `analysis/luma-verification-2b94bbbff9cc4655a065237884b02302`, `analysis/luma-expression-settings-final`, `analysis/luma-installer-1.8.0`.


## 1.9.0 — System monitor, weather city search and daily agenda

Added System and Daily as stable page IDs 7 and 8. Older seven-entry Pages profiles retain all previous switches and user data, with both new pages enabled by default. Settings exposes nine page switches plus Quick Launcher. The shared notch surface morphs between the regular 420 × 164 layout and Daily's 560 × 272 layout using the existing transition clock; clock/battery placement, small page indicators and restrained hover motion remain shared. City and agenda forms live inside the notch, hold pointer-leave closure and navigation while editing, and support Unicode, keyboard selection, Save/Cancel and validation. The native calendar picker uses the existing modal hover recovery on every return path. Today advances across midnight without overwriting a manually selected date or an unfinished draft.

System samples native CPU deltas (GetSystemTimes), physical RAM (GlobalMemoryStatusEx), GPU Engine PDH counters, available Windows thermal zones and active hardware-adapter byte counters (GetIfTable2). GPU utilization reports the busiest engine after aggregating per-process values for that engine; it does not add independent engine percentages. Thermal readings are validated Celsius values converted from Kelvin and labelled as thermal zones, not CPU package temperatures. Unsupported counters stay unavailable. A bounded worker samples once per second while System is visible and every five seconds in the background, with 60 graph samples and a one-snapshot output queue. Disabling System or locking the session stops its worker. No hardware driver, administrator access, shell polling or synthetic production measurements are required.

Weather has an inline city search backed by Open-Meteo Geocoding/GeoNames, with region/country labels, debouncing, stale-query cancellation and a bounded search cache. There is no hardcoded default city or automatic location lookup. A chosen location and last successful current forecast/daily maximum rain probability persist locally. A separate worker uses Windows WinHTTP over verified HTTPS, fixed allowed provider hosts, response-size bounds, timeouts and provider Retry-After cooldown. It refreshes about every 15 minutes, retains explicitly labelled cached data on failure and skips API access until a city is chosen. The closed notch displays a small condition icon without moving its centered clock; the browser/game line remains minimal. Open-Meteo and GeoNames attribution is available directly in Daily. Free public API usage is subject to Open-Meteo's noncommercial terms; commercial distribution needs an appropriate provider arrangement.

Daily combines a Monday-first month calendar, local events, unfinished tasks for the selected day and undated tasks on Today. Users can add a timed/all-day event inline or import a local .ics snapshot. The bounded importer supports folded/escaped text, all-day exclusive end dates, supported timezone/recurrence forms, exclusions and UID-based reimport; unsupported forms produce warnings. It does not authenticate or synchronize Google/Outlook accounts. agenda.json and weather.json remain separate from state.json, and recurrence results are memoized between relevant state changes.

Validation: the full native suite passed (77 unit tests, 51 UI checks and 75 native controls/integration checks) at analysis/luma-verification-ad9a3ec570164ea1943f0c4b5bb43e84. Final refinements then passed 78 unit tests, the same 51 UI checks, four real Daily editor/calendar/picker regressions and two live city-search/forecast/cache-restart checks on the final release. Real hardware checks returned valid CPU/RAM, GPU Engine utilization, a Windows thermal-zone Celsius reading and active-adapter traffic on this machine; other drivers can legitimately report unavailable values. System graphs, Daily agenda, weather and city-search renders were visually inspected. The isolated installer regression passed clean install, upgrade preserving files/preferences/folder/tasks, same-version reinstall and older-version detection. Final artifacts: analysis/luma-daily-final-1.9.0, analysis/luma-daily-native-final-1.9.0, analysis/luma-weather-release-final-1.9.0 and analysis/luma-installer-1.9.0. Installer archive integrity and extracted binary/README hashes are checked against the portable release before delivery.


## 1.10.0 — Custom accent and animated Appearance preview

Added a fifth inline Settings tab, Appearance, with two animated oval eyes on the left and eight named color swatches plus a six-digit RGB HEX field on the right. The eyes reuse idle look/blink poses and are drawn as native vectors. assets/luma-theme-eyes.svg provides a reusable animated currentColor reference without introducing an SVG engine, WebView, dependency or worker into the running application. Color swatches retain their actual RGB colors while the draft is previewed. The shared 60 Hz frame clock runs while Appearance is visible and stops when leaving the tab, closing Settings, hiding under fullscreen or locking the session.

AccentColor is a backwards-compatible per-user state preference with the original Mint default. Renderer brush/pen tokens apply the chosen accent to idle/activity eyes, battery, primary indicators, selections, active switches and primary action shades. Black surfaces, media artwork, text and semantic information/error/recording colors retain their roles. Alpha is preserved through transition rendering. Preview uses the unsaved Settings draft; Save persists an opaque RGB value while preserving current task/water/shelf data, and Close/Escape restores the last saved appearance. Incomplete/invalid HEX cannot be saved. The field supports selection, arrows/Home/End, Backspace/Delete, Ctrl+A and paste. Keyboard tab navigation covers swatches, HEX, Close and Save.

Validation: 80 unit tests, 54 UI/render checks and 78 native controls/integration checks passed in analysis/luma-verification-8beb353db10948a4a0312707757377a4. New coverage includes HEX parsing, default palette and semantic/alpha preservation, old-profile defaults, live draft previews, invalid input protection, frame-timer shutdown, native swatch/HEX editing, Save, restart persistence and Escape cancellation. Appearance normal/blink renders were visually inspected; SVG XML validation passed. All four isolated installer scenarios passed at analysis/luma-installer-1.10.0. The installer archive passed integrity testing and its extracted executable and README SHA256 values match the tested portable release. No new runtime dependency or background worker was added for themes.


## 1.11.0 — Typing, load, clipboard, Night Light and offline expressions

Adapted the supplied SVG concepts to the existing native vector renderer: line-reading oval eyes for typing, facing chevrons with a subtle tremor and falling sweat for sustained CPU/RAM pressure, two rounded check-mark eyes with a squash response for copied text/links, warm amber breathing eyes with small white highlights for Night Light, and asymmetric eyes with a pulsing question mark on connectivity loss. Existing vertical clock transitions, small geometry, custom accent tokens and finite animation lifetimes remain shared. Night Light intentionally uses its warm semantic amber while the saved accent remains unchanged. Copy and other event expressions can take over the low-priority typing response.

Typing uses a process-local Raw Input keyboard sink with legacy input preserved. It reads make/break metadata and aggregate modifier state, counts four key-down events in a short window and retains only timestamps and a bounded count. It does not examine/store virtual-key identities, characters, focused control text or documents. Responses last 2.6 seconds with a 12-second cooldown, yield to interaction/recording/game/minimal/lock states, unregister on opt-out and can re-register immediately when enabled again. RAM pressure is sampled alongside the existing five-second CPU check: at least 90% for 20 seconds, recovery below 80% to re-arm; CPU retains its existing threshold and 75% recovery. No CPU or memory stress is generated.

Night Light opens only the current user's specific state key with query/notify access, waits for registry change notifications and decodes a bounded known CB-v1 state envelope. The initial state is a silent baseline; an off-to-on edge triggers the warm expression, and off cancels it. The format is undocumented by Windows; unknown/missing formats stay unavailable rather than guessing offsets. No display or registry value is changed. Schema reference: https://github.com/kvnxiao/win-nightlight-cli/blob/main/docs/nightlight-registry-format.md. Connectivity also subscribes to Windows NetworkStatusChanged and maintains a separate debounced InternetAccess baseline. Internet-validation transitions can trigger eyes without reintroducing repetitive connected toasts for adapter/IP changes.

Settings → Context adds independent Typing expressions and Night Light expressions switches. The four older context flags migrate to six flags without resetting prior choices or other state, and existing master Activity expressions/Context-aware controls still apply. All new activity collection stops when disabled or locked. No new runtime dependency, worker thread, hook that suppresses input, text log, screenshot collector or permanent frame loop was introduced.

Validation: 85 unit tests, 55 UI checks and 80 native controls/integration checks passed in analysis/luma-verification-feeaba0bf6a141e4991fb1007219a9bf. The final immediate-reenable refinement then passed 56 UI checks on the packaged release at analysis/luma-context-final-1.11.0, including real sink registration, removal and immediate re-registration plus synthetic typing-burst/opt-out checks. Native metadata checks at analysis/luma-context-native-final-1.11.0 verified current Night Light schema recognition and keyboard registration/cleanup without collecting typed content. All 17 expression renders were generated; chevrons/sweat, check marks, amber highlights and the offline question mark were visually inspected. Sustained pressure, Night Light on/off parsing and offline state changes were exercised with controlled fixtures; physical keyboard typing, display-mode changes, resource saturation and network disconnects were not forced. The Settings probe now allows the queued IPC morph to settle on a busy desktop; all native Settings save/restart/feature tests passed. Installer clean install, update, reinstall and older-version fixtures are verified at analysis/luma-installer-1.11.0, followed by archive and executable/README SHA256 parity checks before delivery.
