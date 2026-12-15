# Luma · Afterglow

Iklan Luma 1.20.0 berdurasi 20 detik untuk layar 16:9, 1920 × 1080, 60 fps. Gambar dan musik diproduksi lokal. Semua judul lagu dan aktivitas di layar merupakan data contoh. Adegan Focus melewati sebagian besar sesi 25 menit.

## Isi paket

- `analysis/luma-ad-120/Luma-studio.blend` memuat geometri laptop. Kamera, pencahayaan, panel, tipografi, dan efek dianimasikan oleh `film.py` dan `device.frag` saat render. Tidak ada rig karakter.
- `device.bin` memuat mesh hasil ekspor model. `device.py` adalah pembuat model dan dijalankan hanya di Blender terpisah dengan factory startup. Skrip itu mengosongkan scene prosesnya sendiri.
- `retina` berisi 774 gambar transparan dari renderer asli Luma pada skala 4× dengan data contoh. `capture.rs` merupakan sumber ekspor untuk salinan proyek Luma yang digunakan saat produksi. PNG sudah tersedia di paket.
- `ram.json` mencatat 30 sampel working set proses Luma yang terpasang di PC uji, interval 0,5 detik pada 15 Desember 2026. Median 44.904.448 byte dibulatkan menjadi 45 MB desimal. Pemakaian saat aplikasi aktif dapat berbeda.
- `Afterglow.wav` adalah musik dan efek stereo hasil `music.py`, termasuk notifikasi Focus bawaan Luma.

## Render ulang dari folder hasil ekstrak

Gunakan Windows dengan font Segoe UI, Python 3.10, OpenGL 3.3, dan FFmpeg yang tersedia pada PATH. Jalankan dari folder yang berisi scripts dan analysis. Render ulang menghasilkan file baru di folder kerja dan mengganti hasil render sebelumnya yang namanya sama.

```powershell
python -m pip install moderngl glcontext numpy scipy opencv-python Pillow soundfile
python scripts/luma_spot/music.py
python scripts/luma_spot/film.py --render
$dir = "analysis/luma-ad-120"
ffmpeg -y -i "$dir/picture.mp4" -i "$dir/Afterglow.wav" -c:v copy -c:a aac -b:a 256k -ar 48000 -movflags +faststart -t 20 Luma-Afterglow-1080p60.mp4
```

Gunakan `python scripts/luma_spot/film.py --draft` untuk meninjau pose kamera utama pada `board.jpg`. Video promosi ini memiliki awal dan akhir tersendiri.
