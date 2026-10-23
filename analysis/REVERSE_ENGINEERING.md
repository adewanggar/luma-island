# Analisis Nusa 1.0.0

Tanggal: 23 Oktober 2026. Analisis dilakukan secara lokal dengan MCP REA dan provider Ghidra 12.1.4. Pemulihan perilaku bersifat parsial; tidak ada klaim kesetaraan keseluruhan source code atau binary.

## Identitas

| Artefak | SHA-256 | Temuan |
| --- | --- | --- |
| `NusaSetup.exe` | `63170651afbabd0aefce1a011b01a8fb28c887790e3463da5952e2236c533c99` | PE x86; Inno Setup 6.7.0 Unicode; publisher Rama |
| `original/{app}/nusa.exe` | `2dfa517fe20fb944cd263597e9f731b8245fc2b5253d9f1a241221636e8d1bdb` | PE x86-64; 909312 byte; native Rust |

Installer diekstrak dengan InnoUnp 2.71.2 tanpa memasangnya ke sistem. File rekonstruksi skrip installer ada di `original/install_script.iss`. Ekstraksi menemukan satu payload aplikasi, resource wizard, dan compiled Pascal script. Pascal script installer belum didekompilasi.

## Hasil Ghidra

| Target | Image base | Segment | Fungsi terdefinisi | String terdefinisi |
| --- | --- | --- | --- | --- |
| Installer | `0x400000` | 12 | 2523 | 1998 |
| Aplikasi | `0x140000000` | 8 | 1712 | 833 |

Angka ini adalah inventaris hasil auto-analysis Ghidra, bukan jaminan semua fungsi/string telah ditemukan. PDB `nusa.pdb` direferensikan binary, tetapi berkas PDB tidak tersedia; nama fungsi aplikasi umumnya berupa `FUN_<address>`. Pseudocode adalah keluaran decompiler dan bukan source Rust asli yang dapat dikompilasi.

| Fungsi/koordinat | Pengamatan | Evidence |
| --- | --- | --- |
| `0x140002417` | Handler akhir Pomodoro: short break setelah sesi fokus; long break ketika penghitung mencapai empat; label Focus/Break; pembaruan notifikasi | `ev_2bd5bb48fd557bb2a5c919667feb5b46ea3c5c6b63100edefd8689185b003801` |
| `0x1400454a5` | Pembacaan `water.txt`; key-value seperti bottle, goal, start, end, day, taken, inb, hours dan on; clamp botol 100–2000 ml dan target 500–6000 ml | `ev_efca71d0935c7d6cac116108ace826c51c892ae80570963f639afafb3b8fdd0f` |
| `0x140027ea4` | Fungsi besar yang mencakup resource dan layout UI, termasuk label Pomodoro; 14511 byte body teranalisis | Lengkap di `nusa-evidence.json`; pseudocode di `decompiled/0x140027ea4.c` |
| `0x1400447dd` | Pembuatan komponen teks/resource pengaturan air; label Bottle, Snooze, Drank, Refilled dan Reset | `ev_d579cb7e9624accbc68baab307bf512d11ce48ee6393f1028143de48251fc293` |

Rantai string → xref → containing procedure dipakai untuk menemukan fungsi-fungsi tersebut. Contoh: `Pomodoro` di `0x140095b50` → xref `0x140029b1e` → fungsi `0x140027ea4`. `water.txt` di `0x1400960b5` → `0x1400454f3` → fungsi `0x1400454a5`.

Sebagian dossier melebihi batas transport MCP; REA tetap menyimpan hasil lengkap. Hasil lengkap diekspor ke Evidence bundle, bukan dianggap hilang atau dipotong menjadi bukti lengkap palsu.

## API dan persistensi asli

Import dan string binary menunjukkan Direct2D, DirectComposition, DirectWrite, D3D11, Win32 tray/drag-drop, WinRT GlobalSystemMediaTransportControlsSessionManager, konektivitas, Bluetooth dan HTTP. URL pencarian lirik tertanam adalah `https://lrclib.net/api/search?`. Keberadaan import/string saja tidak membuktikan semua cabang perilaku dijalankan.

Installer menetapkan mutex `NusaNotch.SingleInstance`, instalasi per pengguna, task startup dan desktop, serta HKCU Run untuk opsi startup.

Eksekusi observasi memakai APPDATA/LOCALAPPDATA yang diarahkan ke `analysis/sandbox-roaming` dan `analysis/sandbox-local`. Proses observasi telah dihentikan. File `water.txt` yang benar-benar dihasilkan menunjukkan:

```text
bottle=500
goal=2000
start=480
end=1020
taken=0
inb=500
vis=1
on=1
```

`start`/`end` bernilai menit sejak tengah malam: 08:00 dan 17:00. Ada juga tanggal, bitset fired dan 24 bucket hours. Algoritme persis pengingat dan refill masih belum dipulihkan.

## Pengamatan UI

`observe_native_ui` pada REA mengembalikan capability unavailable karena backend capture tersebut membutuhkan macOS. Auto-analysis Ghidra Windows tetap berfungsi. Sebagai pengganti, jendela milik proses asli dibaca dan dicapture secara lokal melalui Win32/GDI; navigasi dilakukan dalam panel aplikasi tersebut. Posisi pointer dipulihkan setelah capture halaman.

- Jendela komposisi asli: 640×190 piksel pada display observasi.
- Notch tertutup: sekitar 150×30; panel utama: 420×140.
- Lima halaman: musik, Pomodoro, air, shelf dan to-do.
- Halaman media kosong menampilkan `Tidak ada media`.
- Halaman air memiliki progres melingkar dan pilihan grafik.
- To-do kosong memakai panel gelap dengan ikon dan label `No tasks.`.

Capture: `original-music.png`, `original-pomo.png`, `original-water.png`, `original-shelf.png`, `original-todo.png`. Area luar notch pada capture adalah bagian sekitar jendela observasi, bukan bagian desain aplikasi. Referensi tambahan dari halaman publik publisher disimpan di `publisher-reference.html`.

## Rekonstruksi dan validasi

Source baru tersedia di `../src/Nusa.Rebuilt`. Runtime menggunakan WPF untuk UI dan WinRT/COM/PInvoke untuk integrasi Windows. Tidak ada Electron atau WebView.

Pengujian meliputi model timer dan batas hari air, penyimpanan JSON, parsing LRC, aksi kontrol WPF, screenshot panel, serta media SMTC dengan WAV senyap lokal. Tes media memeriksa metadata, pause, seek dan resume melalui session Windows yang sesungguhnya. Pengujian tidak memakai klik otomatis pada player pengguna.

Hasil terakhir dan manifest artefak dicatat di `verification-summary.json`. Tidak ada verifier REA yang menyatakan aplikasi rekonstruksi ekuivalen secara global. `unknowns: 0` pada ekspor REA hanya berarti tidak dibuat entri residual-unknown formal dalam registrinya; itu bukan bukti semua ketidakpastian selesai.

Kesenjangan perilaku/perangkat yang masih diketahui dicatat eksplisit dalam `../README.md`. Animasi/pixel-perfect keseluruhan, refill air, baterai headset, notifikasi Windows, kompatibilitas semua player dan format data asli belum dibuktikan setara.

## Artefak analisis

- `installer-evidence.json` dan `installer-snapshot.json`: bukti dan snapshot installer.
- `nusa-evidence.json` dan `nusa-snapshot.json`: bukti dan snapshot aplikasi.
- `decompiled/*.c`: pseudocode terpilih dari Evidence, bukan source build.
- `ascii-strings.txt`: pemindaian ASCII pendamping; tidak menggantikan inventaris Ghidra dan tidak menghitung semua literal Rust.
- Session Ghidra telah ditutup melalui `close_binary` setelah ekspor; artefak executable asli tidak diubah.
