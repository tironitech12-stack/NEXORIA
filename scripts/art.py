"""Original pixel sprites and ground. Run from the workspace root with Pillow."""
from PIL import Image, ImageDraw
from random import Random
from math import sin, cos
from pathlib import Path
out=Path('apps/client-godot/art')
out.mkdir(exist_ok=True)
r=Random(31)
def canvas(w,h):
 global im,d
 im=Image.new('RGBA',(w,h))
 d=ImageDraw.Draw(im)
def save(name): im.save(out/(name+'.png'))
def poly(points,c): d.polygon(points,'#'+c)
def oval(x,y,w,h,c): d.ellipse((x-w,y-h,x+w,y+h),'#'+c)
def line(x,y,u,v,c,w=1): d.line((x,y,u,v),'#'+c,w)
canvas(1536,1536)
for y in range(1536):
 v=y/24-.5
 center=(35+6*sin(v/6)+2*cos(v/3.7)+.5)*24
 for x in range(1536):
  dist=abs(x-center)+2*sin(y*.17)+sin(y*.53)
  z=sin(x*.017+sin(y*.03))+cos(y*.024)+.55*sin((x+y)*.044)+.24*sin(x*.12+cos(y*.08))+r.random()*.14
  color=['#256045','#2b6945','#307347','#357948','#3d824a','#488b4c','#549651'][max(0,min(6,int(z*1.55+3)))]
  if dist<76:color='#997048' if dist>73 else '#d7ac68' if dist>68 else '#ffe39b' if dist>64 else '#b5f4dc' if dist>62 else '#44cecb' if dist>54 else '#2cbfc8' if dist>44+z*5 else '#22aec0' if dist>26+z*7 else '#1d9bb2'
  d.point((x,y),color)
for _ in range(32000):
 x,y=r.randrange(1536),r.randrange(1536)
 a,b,c,_=im.getpixel((x,y))
 if c>b or a>b:continue
 k=r.choice([-15,15,8,-9])
 d.line((x,y,x+r.randrange(1,5),y),(a+k,b+k,c+k))
 if r.random()<.08:
  for j in [-2,0,2]:line(x,y,x+j,y-r.randint(2,4),'215e40')
  line(x,y,x-1,y-2,'8dbd58')
  if r.random()<.24:
   for i in range(3):
    u=x+r.randint(-4,4);v=y+r.randint(-5,1)
    oval(u,v,1,1,r.choice(['ffce47','fff0b5','ef9757']))
save('vale')
for i in range(3):
 canvas(58,82)
 for dx in [-9,-6,6,10]:
  line(29,63,29+dx,79-abs(dx)//2,'38252a',4)
  line(29,63,29+dx,78-abs(dx)//2,'945439',2)
 line(29,28,29,76,'38252a',8);line(28,32,28,76,'864632',5);line(27,56,27,74,'c17948',2)
 if i<2:
  pal=['102e30','124132','19553a','277046','3e9251','69b55e'] if i==0 else ['102830','143d37','195145','22674b','338158','589c60']
  for j in range(5):
   y=60-j*10;w=26-j*4
   for side in (1,-1):
    for b in range(5):
     x=29+side*int(w*(1-b*.18));v=y+int(b*1.8)+r.randint(-2,2)
     for k in range(4):
      u=29+int((x-29)*(1-k*.09))
      poly([(29,y-24),(u-side*5,v-9-k*2),(u+side*2,v-3-k*2),(u-side*2,v-4-k*2),(u,v-k*2),(29,y-6-k*2)],pal[k+(side<0)])
   line(28,y-18,23,y-9,pal[5])
 else:
  for j in range(42):
   x=r.randint(11,47);y=r.randint(24,51)-int(9-abs(x-29)*.7)
   for k,c in enumerate(['143931','215738','36773d','52943f','80b648','b3d34f']):
    oval(x-k//2,y-k*2,10-k,9-k,c)
 save('tree'+str(i))
for i in range(4):
 canvas(20,29)
 rows=['......ooooo','....oohhhhoo','...ohhlllhhho','..ohhllhhhhho','..ohhhhhhhhhho','..ohhhhhhsshho','..ohhssshsssho','..ohssssssssho','..ohsossssosho','..ossossssohso','...otsssssssto','....ottssstto','.....oottt oo','....ocwwwwco','...owccwwccwo','...oscwccwcso','..ostcwccwctso','..ostcccccc tso','..otsooooootso','...oobbbbbboo','....obbbbbb o','....obboobbo','....otsootso','....otsootso','....ooo.ooo']
 colors=dict(o='271e2a',h=['422737','542f21','272235','843d29'][i],l=['7e4541','ad6741','50415b','d96b37'][i],s=['f4b477','b76d46','ffd09a','d98956'][i],t=['b36a48','7c4236','d08a5b','954b39'][i],c=['dc5c33','2e8c97','905591','508547'][i],w='ffdf96',b='603736')
 for y,row in enumerate(rows):
  for x,ch in enumerate(row.replace(' ','')):
   if ch in colors:d.point((x+2,y+3),'#'+colors[ch])
 line(5,9,14,9,'ffbb49');line(5,8,12,8,'e06136')
 save('person'+str(i))
canvas(26,18)
for x,y in [(7,11),(17,10),(12,7)]:
 for j,c in enumerate(['163c30','286637','489235','85bb40']):oval(x,y-j*2,6-j,5-j,c)
for x,y in [(6,8),(11,5),(18,9),(14,10),(9,12)]:
 oval(x,y,1,1,'a22d3a');line(x-1,y-1,x,y-1,'ff7950')
save('fruit')
canvas(27,18)
for x,y in [(9,14),(17,15)]:
 for j,c in enumerate(['273539','526263','89938a','c6c4a7']):
  poly([(x-8+j,y-j),(x-5+j,y-9),(x+1,y-12),(x+7-j,y-6-j),(x+7-j,y-j*3)],c)
save('stone')
canvas(20,17)
for x in range(1,19,2):
 y=r.randint(2,10);line(10,16,x,y,'1c4c34',3);line(10,14,x,y,'a5c84c');line(x,y,x,y-2,'f1bf62')
save('reed')
canvas(48,38)
poly([(0,33),(17,4),(31,4),(47,35),(12,37)],'482e25')
for x in range(16,33,2):line(x,5,x+14,33,r.choice(['dab05a','b68040','925030']),3)
line(17,3,2,35,'dd9b55',3);line(17,3,30,35,'ffce77',3)
save('hut')
for i in range(2):
 canvas(26,20)
 c=['eee0b2','675764'][i]
 for x in (6,15):line(x,12,x-2,18,'3a3030',3)
 oval(10,12,8,5,c);oval(17,8,5,5,c);oval(21,10,3,2,c)
 for x in [14,19]:poly([(x-2,6),(x-1,0),(x+2,6)],c)
 oval(19,7,1,1,'211d26');line(23,9,24,9,'211d26');line(2,12,0,7,c,3)
 line(6,9,12,9,'ffffff' if not i else '918382')
 save('animal'+str(i))

