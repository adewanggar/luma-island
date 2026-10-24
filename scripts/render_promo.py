"""Package the native Luma demo capture for social media. Uses local FFmpeg/NumPy.
Creates an original, quiet synthesized soundtrack; does not upload anything.
"""
import argparse, json, math, subprocess, textwrap, wave
from pathlib import Path
import numpy as np

CHAPTERS = [
 (0,5.3,'01 / IDLE MASCOT','Desktop yang punya ekspresi.','Mata melirik dan berkedip, lalu kembali menjadi jam.'),
 (5.3,10,'02 / MUSIC','Cukup arahkan kursor.','Notch terbuka halus. Musik dan kontrolnya langsung dekat.'),
 (10,14,'03 / FOCUS','Saatnya fokus.','Mulai sesi fokus tanpa berpindah jendela.'),
 (14,17,'04 / WATER TRACKER','Jangan lupa minum.','Catat air minum dengan satu klik.'),
 (17,21,'04 / WATER TRACKER','Atur dari notch.','Ukuran botol, target, dan pengingat ada di sini.'),
 (21,24,'05 / FILE SHELF','Simpan untuk nanti.','File penting tetap dekat dan mudah ditemukan.'),
 (24,30,'06 / TASKS','Ide datang? Catat.','Tambah tugas langsung di notch, tanpa popup baru.'),
 (30,34,'07 / CLIPBOARD','Yang di-copy, tetap dekat.','Teks, link, dan gambar. Pin yang ingin disimpan.'),
 (34,40,'08 / CAPTURE','Tangkap momen penting.','Screenshot dan kontrol rekam. Durasi tetap terlihat.'),
 (40,44,'09 / SYSTEM MONITOR','Lihat kondisi perangkat.','CPU, GPU, RAM, suhu, dan lalu lintas jaringan dalam grafik mini.'),
 (44,46,'10 / DAILY OVERVIEW','Sekilas tentang harimu.','Cuaca, kalender, dan agenda dalam satu tempat.'),
 (46,50,'10 / DAILY OVERVIEW','Beri ruang untuk rencana.','Tambahkan agenda langsung di notch.'),
 (50,54,'10 / WEATHER','Kotamu, pilihanmu.','Cari kota dengan nama wilayah dan negara yang jelas.'),
 (54,57,'11 / SETTINGS','Semuanya tetap di notch.','Pengaturan melebar di permukaan yang sama.'),
 (57,60,'11 / FEATURES','Aktifkan yang kamu perlu.','Pilih fitur yang tampil. Data tetap tersimpan.'),
 (60,62,'11 / CONTEXT','Mengikuti aktivitasmu.','Atur clipboard, mikrofon, download, dan mode game.'),
 (62,64,'11 / CLIPBOARD SETTINGS','Kamu yang mengatur.','Atur riwayat dan berapa lama item disimpan.'),
 (64,66,'12 / APPEARANCE','Warna sesuai karaktermu.','Preview mata bergerak di kiri. Pilihan warna di kanan.'),
 (66,68,'12 / APPEARANCE','Lilac.','Satu pilihan, langsung terasa berbeda.'),
 (68,70,'12 / APPEARANCE','Rose.','Tetap tenang, dengan sedikit karakter.'),
 (70,72,'12 / APPEARANCE','Sky.','Pilih dari delapan warna siap pakai.'),
 (72,76,'12 / CUSTOM HEX','Atau buat warnamu sendiri.','Masukkan HEX. Lihat preview, lalu simpan.'),
 (76,81,'12 / YOUR THEME','Sekarang, lebih kamu.','Warna pilihan mengikuti mata dan aksen Luma.'),
 (81,86,'13 / QUICK LAUNCHER','Temukan. Buka. Lanjut.','Cari aplikasi, file, website, atau perintah dari notch.'),
 (86,90,'14 / NOTIFICATIONS','Kabar kecil, gerakan halus.','Contoh notifikasi USB yang membentuk ulang notch.'),
 (90,95,'LUMA / WINDOWS NATIVE','Beri desktopmu sedikit hidup.','Musik. Fokus. Ide. Semuanya sedikit lebih dekat.'),
]
FONT = "C\\:/Windows/Fonts/segoeui.ttf"
BOLD = "C\\:/Windows/Fonts/segoeuib.ttf"


def soundtrack(root, seconds=95):
 rate=48000
 t=np.arange(rate*seconds,dtype=np.float64)/rate
 stereo=np.zeros((len(t),2),dtype=np.float64)
 chords=[[48,55,59,62],[45,52,55,59],[41,48,52,57],[43,50,55,59]]
 for block,start in enumerate(range(0,seconds,8)):
  mask=(t>=start)&(t<start+8);u=t[mask]-start
  env=np.minimum(u/.8,1)*np.minimum((8-u)/1.2,1)
  for voice,note in enumerate(chords[block%4]):
   freq=440*2**((note-69)/12)
   tone=(np.sin(2*np.pi*freq*u)+.16*np.sin(2*np.pi*freq*2*u))*.025*env
   pan=.2+.6*voice/3
   stereo[mask,0]+=tone*math.sqrt(1-pan);stereo[mask,1]+=tone*math.sqrt(pan)
 for beat,start in enumerate(np.arange(.5,seconds,.75)):
  length=min(int(rate*.8),len(t)-int(start*rate))
  if length<=0:continue
  u=np.arange(length)/rate
  note=chords[int(start//8)%4][(beat*3)%4]+24
  freq=440*2**((note-69)/12)
  tone=np.sin(2*np.pi*freq*u+.12*np.sin(2*np.pi*freq*2*u))*(1-np.exp(-u*160))*np.exp(-u*6)*.04
  index=int(start*rate);pan=.3+.4*((beat%4)/3)
  stereo[index:index+length,0]+=tone*math.sqrt(1-pan);stereo[index:index+length,1]+=tone*math.sqrt(pan)
 # A short cross-channel ambience, created entirely from these synthesized notes.
 delay=int(rate*.19)
 stereo[delay:,0]+=.13*stereo[:-delay,1].copy();stereo[delay:,1]+=.13*stereo[:-delay,0].copy()
 envelope=np.minimum(t/1.5,1)*np.minimum((seconds-t)/2,1)
 stereo*=envelope[:,None]
 peak=np.max(np.abs(stereo));stereo*=.24/max(peak,.001)
 with wave.open(str(root/'Luma-original-ambient.wav'),'wb')as f:
  f.setnchannels(2);f.setsampwidth(2);f.setframerate(rate);f.writeframes((np.clip(stereo,-1,1)*32767).astype('<i2').tobytes())


def text_filter(path,x,y,size,color='white',bold=False,enable=None):
 f=f"drawtext=fontfile='{BOLD if bold else FONT}':textfile='{path}':expansion=none:x={x}:y={y}:fontsize={size}:fontcolor={color}:line_spacing=12"
 return f+(f":enable='{enable}'" if enable else '')


def run(root,layout):
 portrait=layout=='vertical'
 w,h=(1080,1920)if portrait else(1920,1080)
 dst=root/('Luma-Full-Vertical-1080x1920-60fps.mp4'if portrait else'Luma-Full-Landscape-1920x1080-60fps.mp4')
 caps=root/'captions';caps.mkdir(exist_ok=True)
 for file,text in {'brand':'Luma','sub':'Notch untuk Windows.','eyebrow':'A LITTLE LIGHT FOR YOUR DESKTOP','demo':'DEMO UI / DATA CONTOH','footer':'Luma 1.10.0 / Native Windows','repo':'github.com/adewanggar/luma-island'}.items():
  (caps/(file+'.txt')).write_text(text,encoding='utf-8')
 if portrait:
  graph=[f'color=c=0x101722:s={w}x{h}:r=60:d=95[bg]', '[0:v]scale=1080:506:flags=lanczos[demo]', '[bg][demo]overlay=0:610:shortest=1:format=auto[v0]']
  filters=[text_filter('captions/eyebrow.txt',72,243,22,'0x93A6C0'),text_filter('captions/brand.txt',66,282,112,bold=True),text_filter('captions/sub.txt',76,425,36,'0xB6C5D7'),text_filter('captions/demo.txt',756,245,18,'0x8192A9'),text_filter('captions/footer.txt',72,1740,24,'0x96A9C1'),text_filter('captions/repo.txt',72,1790,24,'0x7DEBD5')]
 else:
  graph=[f'color=c=0x101722:s={w}x{h}:r=60:d=95[bg]', '[0:v]scale=1280:600:flags=lanczos[demo]', '[bg][demo]overlay=560:260:shortest=1:format=auto[v0]']
  filters=[text_filter('captions/brand.txt',72,62,90,bold=True),text_filter('captions/sub.txt',77,176,28,'0xB6C5D7'),text_filter('captions/demo.txt',1530,93,20,'0x8192A9'),text_filter('captions/footer.txt',80,965,22,'0x96A9C1'),text_filter('captions/repo.txt',1220,965,24,'0x7DEBD5')]
 for i,(start,end,kicker,title,body)in enumerate(CHAPTERS):
  # No footage is invented here: captions are placed outside the native render.
  for suffix,text,width in [('k',kicker,50),('t',title,31 if portrait else 17),('b',body,48 if portrait else 29)]:
   (caps/f'{i}-{suffix}.txt').write_text('\n'.join(textwrap.wrap(text,width)),encoding='utf-8')
  enable=f'gte(t,{start})*lt(t,{end})'
  if portrait:
   filters +=[text_filter(f'captions/{i}-k.txt',72,1220,24,'0x7DEBD5',enable=enable),text_filter(f'captions/{i}-t.txt',72,1274,52,bold=True,enable=enable),text_filter(f'captions/{i}-b.txt',72,1420,29,'0xB6C5D7',enable=enable)]
  else:
   filters +=[text_filter(f'captions/{i}-k.txt',80,335,20,'0x7DEBD5',enable=enable),text_filter(f'captions/{i}-t.txt',77,391,43,bold=True,enable=enable),text_filter(f'captions/{i}-b.txt',80,560,25,'0xB6C5D7',enable=enable)]
 filters+=['setsar=1','format=yuv420p']
 graph+=['[v0]'+','.join(filters)+'[v]']
 script=root/f'compose-{layout}.ffscript';script.write_text(';\n'.join(graph),encoding='utf-8')
 command=['ffmpeg','-hide_banner','-loglevel','warning','-i','Luma-native-master-60fps.mp4','-i','Luma-original-ambient.wav','-filter_complex',script.read_text(encoding='utf-8'),'-map','[v]','-map','1:a:0','-c:v','libx264','-preset','veryfast','-crf','18','-threads','4','-c:a','aac','-b:a','160k','-ar','48000','-r','60','-t','95','-movflags','+faststart','-metadata','title=Luma - Native Windows Notch','-y',dst.name]
 with(root/f'encode-{layout}.log').open('w',encoding='utf-8')as log:
  subprocess.run(command,cwd=root,stdout=log,stderr=subprocess.STDOUT,check=True)
 print('DONE '+str(dst),flush=True)
 return dst


def short(root):
 intervals=[(0,10),(10,14),(14,17),(30,34),(40,46),(64,78),(90,95)]
 parts=[];labels=[]
 for i,(a,b)in enumerate(intervals):
  parts.extend([f'[0:v]trim=start={a}:end={b},setpts=PTS-STARTPTS[v{i}]',f'[0:a]atrim=start={a}:end={b},asetpts=PTS-STARTPTS[a{i}]']);labels.append(f'[v{i}][a{i}]')
 parts.append(''.join(labels)+f'concat=n={len(intervals)}:v=1:a=1[v][a]')
 script=root/'short.ffscript';script.write_text(';\n'.join(parts),encoding='utf-8')
 target=root/'Luma-Highlight-Vertical-47s-60fps.mp4'
 with(root/'encode-highlight.log').open('w',encoding='utf-8')as log:
  subprocess.run(['ffmpeg','-hide_banner','-loglevel','warning','-i','Luma-Full-Vertical-1080x1920-60fps.mp4','-filter_complex',script.read_text(encoding='utf-8'),'-map','[v]','-map','[a]','-c:v','libx264','-preset','veryfast','-crf','18','-threads','4','-c:a','aac','-b:a','160k','-pix_fmt','yuv420p','-movflags','+faststart','-y',target.name],cwd=root,stdout=log,stderr=subprocess.STDOUT,check=True)
 print('DONE '+str(target),flush=True)
 return target


def main():
 parser=argparse.ArgumentParser();parser.add_argument('root',type=Path);parser.add_argument('--layout',choices=['vertical','landscape','highlight','audio','all'],default='all');args=parser.parse_args();root=args.root.resolve()
 assert(root/'capture-notes.txt').exists(),'Expected native demo capture'
 if args.layout in ('audio','all'):soundtrack(root)
 if args.layout in ('vertical','landscape'):run(root,args.layout)
 if args.layout=='all':run(root,'vertical');run(root,'landscape')
 if args.layout in ('highlight','all'):short(root)
 (root/'chapters.json').write_text(json.dumps(CHAPTERS,ensure_ascii=False,indent=2),encoding='utf-8')

if __name__=='__main__':main()
