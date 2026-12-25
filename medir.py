import sys
from PIL import Image
im=Image.open(sys.argv[1]).convert('RGB'); W,H=im.size
h=lambda p:'%02x%02x%02x'%p
def runs(pts):
    out=[];s=0
    for i in range(1,len(pts)+1):
        if i==len(pts) or pts[i]!=pts[s]: out.append((s,i-s,h(pts[s]))); s=i
    return out
for a in sys.argv[2:]:
    k,v=a[0],int(a[1:])
    r=runs([im.getpixel((v,y)) for y in range(H)] if k=='x' else [im.getpixel((x,v)) for x in range(W)])
    print(a,' '.join('%d+%d:%s'%t for t in r)[:3500]); print()
