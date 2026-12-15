from PIL import Image,ImageDraw,ImageFont
def font(sz,weight='sb'):
 return ImageFont.truetype('C:/Windows/Fonts/'+{'sb':'seguisb','b':'segoeuib','r':'segoeui','l':'segoeuil','m':'seguisli','ar':'arialbd'}[weight]+'.ttf',sz)
def desktop():
 im=Image.new('RGBA',(2720,1642))
 d=ImageDraw.Draw(im)
 d.rectangle((0,1557,2720,1642),fill=(14,21,37,212))
 d.line((0,1557,2720,1557),fill=(220,225,255,60))
 for x in [1125,1149]:
  for y in [1577,1601]: d.rectangle((x,y,x+20,y+20),fill='#55b9ff')
 d.ellipse((1221,1581,1248,1608),outline='white',width=4);d.line((1245,1604,1256,1616),fill='white',width=5)
 d.rounded_rectangle((1301,1583,1343,1616),5,fill='#8bc6ff');d.rounded_rectangle((1312,1578,1349,1610),4,fill='white')
 d.rounded_rectangle((1382,1579,1405,1601),4,fill='#ffca41');d.rounded_rectangle((1382,1585,1430,1618),5,fill='#ffb62b');d.rounded_rectangle((1382,1592,1430,1618),5,fill='#ffda61')
 d.ellipse((1465,1576,1511,1622),fill='#4596fb');d.arc((1465,1576,1511,1622),185,356,fill='#56f5d6',width=12)
 d.ellipse((1479,1590,1497,1608),fill='#10294c')
 d.rounded_rectangle((1549,1577,1593,1620),9,fill='#050812');d.ellipse((1558,1590,1566,1606),fill='#85fddc');d.ellipse((1576,1590,1584,1606),fill='#85fddc')
 d.text((2669,1598),'10:08',font=font(23),anchor='rm',fill='white')
 d.rounded_rectangle((2544,1589,2574,1606),4,outline='white',width=2);d.rectangle((2548,1593,2565,1602),fill='white')
 for i in range(3):d.arc((2500-7*i,1595-7*i,2506+7*i,1601+7*i),220,320,fill='white',width=3)
 return im
def keys_image():
 im=Image.new('RGBA',(2500,1050));d=ImageDraw.Draw(im)
 labels=[['esc']+['F'+str(i) for i in range(1,13)]+['del','O'],list('`1234567890-=')+['Back'],['Tab']+list('QWERTYUIOP[]')+['|'],['Caps']+list("ASDFGHJKL;:")+['Enter'],['Shift']+list('ZXCVBNM,./')+['Shift'],['Ctrl','Fn','Win','Alt','','Alt','<','^','v','>']]
 rows=[[1]*15,[1]*13+[2],[1.5]+[1]*12+[1.5],[1.8]+[1]*11+[2.2],[2.3]+[1]*10+[2.7],[1,1,1.25,1.25,5.5,1.25,1,1,1,0.75]]
 for i,row in enumerate(rows):
  x=-.836
  for w,label in zip(row,labels[i]):
   dx=1.672*w/sum(row)
   d.text(((x+dx/2+.86)/1.72*2500,(.063+i*.115)/.72*1050),label,font=font(40 if len(label)==1 else 29),anchor='mm',fill='white')
   x+=dx
 return im
