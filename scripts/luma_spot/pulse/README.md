# Luma / Pulse

Film peluncuran Luma 1.20 untuk Windows. Durasi 20 detik dengan 1.200 frame pada 60 fps. Musik stereo 120 BPM menyertakan bunyi pengingat istirahat asli dari Luma.

## Render dari arsip

Ekstrak seluruh ZIP dengan susunan folder aslinya. Buka PowerShell di folder yang memuat `analysis`, `assets` dan `scripts`. Versi ini menggunakan Windows, Python 3.10, OpenGL 3.3, GPU NVIDIA dengan NVENC, dan FFmpeg dengan encoder `h264_nvenc` di PATH. Font utama adalah Montserrat Variable pada folder font pengguna. Jika tidak tersedia, renderer menggunakan Segoe UI.

```powershell
python -m pip install numpy scipy opencv-python Pillow soundfile moderngl glcontext
$d = "analysis/luma-pulse-120"
$film = "scripts/luma_spot/pulse/pulse.py"
python -B $film --size board --frames 2.5 4.3 7 9.5 11.7 12.8 15.8 19 --name preview
python -B $film --size uhd --render 0 1200 --name wide
ffmpeg -y -i "$d/wide.mp4" -i "$d/Pulse.wav" -map 0:v -map 1:a -c:v copy -c:a aac -b:a 320k -ar 48000 -movflags +faststart -t 20 Luma-Pulse-4K60.mp4
```

Pratinjau tersimpan di `analysis/luma-pulse-120/preview.jpg`. Untuk versi vertikal dan salinan Full HD, lanjutkan dengan perintah berikut.

```powershell
python -B $film --size vertical --render 0 1200 --name reel
ffmpeg -y -i "$d/reel.mp4" -i "$d/Pulse.wav" -map 0:v -map 1:a -c:v copy -c:a aac -b:a 320k -ar 48000 -movflags +faststart -t 20 Luma-Pulse-Vertical-1080x1920.mp4
ffmpeg -y -i Luma-Pulse-4K60.mp4 -vf "scale=1920:1080:flags=lanczos" -c:v libx264 -crf 16 -pix_fmt yuv420p -c:a copy -movflags +faststart Luma-Pulse-1080p60.mp4
```

## Menyunting film

- `Luma-Pulse.blend` berisi model laptop. Skrip Blender `machine.py` membangun geometri dan mengekspor data `device.bin` serta `lid.txt`. Arsip sudah memuat dua berkas ini sehingga render film bisa berjalan tanpa membuka Blender.
- Gerak kamera, bukaan layar, dan komposisi vertikal diatur dalam `lens.py`. Lihat `pulse.py` untuk waktu pengambilan frame, teks dan render. Shader GLSL menangani pencahayaan dan efek optik.
- Folder `frames` memuat tampilan transparan dari renderer asli Luma. Beberapa frame ditahan selama gerakan kamera. Nomor berkas mengikuti posisi di film. `capture.rs` adalah referensi dari salinan aplikasi khusus produksi. Semua gambar yang diperlukan sudah tersedia.
- Musik dan efek sudah tercampur di `Pulse.wav` dengan kedalaman 24 bit dan laju 48 kHz. Untuk membuatnya lagi, jalankan `python scripts/luma_spot/pulse/score.py`. Perintah ini akan menimpa WAV di folder kerja.

## Data demo

Nama lagu dan jam menggunakan data contoh. Timer fokus 25 menit dipercepat untuk iklan. Angka 13,9 MB adalah contoh penggunaan memori saat idle dari kolom Memory di Task Manager pada satu PC Windows 11. Pemakaian aktual bergantung pada perangkat dan aktivitas. Angka ini berasal dari tangkapan layar pemilik proyek.
