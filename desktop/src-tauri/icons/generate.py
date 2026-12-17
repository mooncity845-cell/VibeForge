from PIL import Image, ImageDraw
from pathlib import Path
p=Path(__file__).parent
im=Image.new('RGBA',(256,256),(17,23,29,255))
d=ImageDraw.Draw(im)
d.rounded_rectangle((24,24,232,232),radius=52,fill=(23,43,38),outline=(67,100,83),width=4)
for x,y,h,c in [(62,86,86,(101,184,148)),(112,62,132,(160,249,203)),(162,91,78,(126,221,174))]:
    d.rounded_rectangle((x,y,x+34,y+h),radius=10,fill=c)
im.save(p/'icon.png')
im.save(p/'icon.ico',sizes=[(16,16),(32,32),(48,48),(64,64),(128,128),(256,256)])
