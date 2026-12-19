import sys, subprocess
from PIL import Image
out=sys.argv[1]
subprocess.run(["xwd","-root","-silent","-display",":99","-out","/tmp/x.xwd"],check=True)
# parse xwd (32bpp)
import struct
d=open("/tmp/x.xwd","rb").read()
hs=struct.unpack(">25I",d[:100]); hdr=hs[0]; w=hs[4]; h=hs[5]; bpl=hs[12]; ncol=hs[19]
off=hdr+ncol*12
img=Image.frombuffer("RGBA",(w,h),d[off:off+bpl*h],"raw","BGRA",bpl,1).convert("RGB")
img.save(out)
