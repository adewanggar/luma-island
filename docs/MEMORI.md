# Membaca pemakaian memori Luma

[← Kembali ke README](../README.md#memori-dan-privasi)

**13,9 MB** adalah angka yang terlihat di kolom **Memory** pada tangkapan layar Task Manager saat Luma idle di satu PC Windows 11. Itu satu pengamatan. Nilainya bisa berubah ketika lagu berganti, sampul dimuat, atau Windows mengatur ulang halaman memori.

## Pengukuran Luma 1.21.0

Pada 15 Desember 2026, proses Luma yang sudah berjalan di PC Windows 11 yang sama diamati selama 60 detik. Pengukuran dilakukan di latar belakang tanpa menjalankan ulang Luma atau mengosongkan memorinya. Ada 61 sampel dengan jeda sekitar satu detik. Sesi ini terpisah dari tangkapan layar Task Manager.

| Metrik Windows | Minimum | Median | Maksimum |
| --- | ---: | ---: | ---: |
| Private working set | 6,4 MiB | **6,6 MiB** | 6,9 MiB |
| Total working set | 81,8 MiB | **82,2 MiB** | 82,4 MiB |
| Private commit | 15,0 MiB | **15,6 MiB** | 15,7 MiB |

- **Private working set** menghitung halaman RAM yang saat itu hanya digunakan Luma. Ini metrik yang paling dekat dengan kolom Memory pada tab Processes.
- **Total working set** mencakup juga halaman yang bisa dipakai bersama proses lain, misalnya pustaka Windows.
- **Private commit** menghitung alokasi memori privat yang dijamin Windows. Sebagiannya bisa berada di luar RAM.

Ketiga angka tersebut saling tumpang tindih. Jangan menjumlahkannya. Lihat [penjelasan Microsoft tentang working set](https://learn.microsoft.com/en-us/windows/win32/procthread/process-working-set) dan [definisi penghitung memori proses](https://learn.microsoft.com/en-us/windows/win32/api/psapi/ns-psapi-process_memory_counters_ex2).

[Unduh 61 sampel dalam CSV](memory-1.21.csv). Waktu dihitung sejak pengukuran dimulai. Ukuran pada CSV menggunakan byte dan tabel menggunakan MiB, dengan 1 MiB setara 1.048.576 byte.

## Mengapa versi awal video Pulse menampilkan 45 MB?

Versi awal memakai **total working set** Luma 1.20.0. Median 30 sampel selama 15 detik adalah 44.904.448 byte, sekitar 45 MB atau 42,8 MiB. Angka itu termasuk halaman bersama. Versi aplikasi, waktu pengamatan, dan kondisi pemutaran juga berbeda, sehingga selisihnya tidak menunjukkan kenaikan atau penurunan RAM antarversi.

## Cek di PC sendiri

Buka **Task Manager → Details**, cari `Luma.exe`, lalu gunakan **Select columns** untuk membandingkan *Memory (private working set)*, *Working set (memory)*, dan *Commit size*. Nama kolom mengikuti bahasa Windows.

Untuk melihat satu sampel dari PowerShell saat Luma berjalan, jalankan perintah berikut.

```powershell
Get-CimInstance Win32_PerfFormattedData_PerfProc_Process -Filter "Name='Luma'" |
    Select-Object IDProcess,
        @{Name='PrivateWS_MiB'; Expression={[math]::Round($_.WorkingSetPrivate / 1MB, 1)}},
        @{Name='TotalWS_MiB'; Expression={[math]::Round($_.WorkingSet / 1MB, 1)}},
        @{Name='PrivateCommit_MiB'; Expression={[math]::Round($_.PrivateBytes / 1MB, 1)}}
```

Untuk membandingkan dua versi, gunakan profil, lagu, ukuran layar, dan durasi pengamatan yang sama. Bandingkan kolom yang sama pada kedua pengukuran.
