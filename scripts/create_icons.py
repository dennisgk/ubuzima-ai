import pathlib,json,resvg_py
from PIL import Image
r=pathlib.Path(__file__).resolve().parents[1]
png=resvg_py.svg_to_bytes(svg_string=(r/'assets/logo.svg').read_text(),width=1024,height=1024)
(r/'assets/icon.png').write_bytes(png)
im=Image.open(r/'assets/icon.png').convert('RGBA');bg=Image.new('RGBA',(1024,1024),'white');bg.alpha_composite(im);bg=bg.convert('RGB')
folder=r/'apps/ios/Assets.xcassets/AppIcon.appiconset';entries=[]
for size,scale in [(20,2),(20,3),(29,2),(29,3),(40,2),(40,3),(60,2),(60,3),(1024,1)]:
 name=f'icon-{size}-{scale}.png';bg.resize((size*scale,size*scale),Image.Resampling.LANCZOS).save(folder/name);entries.append({'idiom':'ios-marketing' if size==1024 else 'iphone','size':f'{size}x{size}','scale':f'{scale}x','filename':name})
(folder/'Contents.json').write_text(json.dumps({'images':entries,'info':{'author':'xcode','version':1}},indent=2))
