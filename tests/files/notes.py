"""Makes the videos of this folder whose name begins with “notes-”. Each one hides notes in the places where cameras and
programs write them. Use: python3 notes.py <a complete FFmpeg> <this folder>"""
import os
import re
import struct
import subprocess
import sys
import zlib

D,O=sys.argv[1],os.path.join(sys.argv[2],'notes-')
def d(*a,inp=None):
    r=subprocess.run([D,'-hide_banner','-loglevel','error','-y',*a],input=inp,capture_output=True)
    if r.returncode: print('dev',a[-1],r.stderr.decode()[-300:])
    return r.stdout
def esc(b):
    o=bytearray(); z=0
    for x in b:
        if z>=2 and x<=3: o.append(3); z=0
        o.append(x); z=0 if x else z+1
    return bytes(o)
def msg(t,p):
    h=b''
    while t>=255: h+=b'\xff'; t-=255
    h+=bytes([t]); n=len(p)
    while n>=255: h+=b'\xff'; n-=255
    return h+bytes([n])+p
CC=b'\xb5\x00\x31GA94\x03\xc1\xff\xfc\x94\x20\xff'
NOTE=bytes(range(16))+b'a secret place 52.5, 13.4 \0\0\0\0\1\2\3'
OTHER=b'\xb5\x12\x34 a secret maker'
MDCV=struct.pack('>HHHHHHHHII',13250,34500,7500,3000,34000,16000,15635,16450,10000000,1)
CLL=struct.pack('>HH',1000,400)
def nals(b):
    p=[m.start() for m in re.finditer(b'\0\0\1',b)]+[len(b)]; return [b[a+3:e].rstrip(b'\0') if e!=len(b) else b[a+3:e] for a,e in zip(p,p[1:])]
def insert(raw,hevc):
    out=b''; seen=0
    for n in nals(raw):
        t=(n[0]>>1)&63 if hevc else n[0]&31; vcl=t<32 if hevc else t in(1,5)
        first=vcl and (n[2]&0x80 if hevc else n[1]&0x80)
        if first:
            seen+=1; h=b'\x4e\x01' if hevc else b'\x06'
            for body in (msg(5,NOTE)+msg(4,CC)+msg(137,MDCV)+msg(5,NOTE*8), msg(5,NOTE), msg(144,CLL)+msg(4,OTHER), msg(4,CC)): out+=b'\0\0\0\1'+h+esc(body+b'\x80')
            out+=b'\0\0\0\1'+(b'\x60\x01' if hevc else b'\x1e')+b'a secret unit'
        out+=b'\0\0\0\1'+n
    return out,seen
src=['-f','lavfi','-i','testsrc2=s=128x72:r=10:d=1']; snd=['-f','lavfi','-i','sine=440:d=1']
for name,enc,fmt in (('h264','h264_videotoolbox','h264'),('hevc','hevc_videotoolbox','hevc')):
    raw=d(*src,'-c:v',enc,'-b:v','60k','-f',fmt,'-'); b,n=insert(raw,name=='hevc'); open(O+name+'.raw','wb').write(b)
    for c in ('mp4',): d('-r','10','-f',fmt,'-i',O+name+'.raw',*snd,'-c:v','copy','-c:a','aac',*(['-tag:v','hvc1'] if name=='hevc' and c!='mkv' else []),O+f'{name}.{c}')
    print(name,n,os.path.getsize(O+name+'.mp4'))
for name,enc in (('mpeg2','mpeg2video'),('mpeg4','mpeg4')):
    fmt='mpeg2video' if name=='mpeg2' else 'm4v'; raw=d(*src,'-c:v',enc,'-b:v','90k','-f',fmt,'-'); code=b'\0\0\1\0' if name=='mpeg2' else b'\0\0\1\xb6'
    parts=raw.split(code); b=parts[0]
    for x in parts[1:]:
        if name=='mpeg4': b+=b'\0\0\1\xb2a secret place'+code+x
        else:
            i=x.find(b'\0\0\1',1); j=x.find(b'\0\0\1\1'); k=j if j>=0 else i; b+=code+x[:k]+b'\0\0\1\xb2a secret place\0\0\1\xb2'+CC[3:]+x[k:]
    open(O+name+'.raw','wb').write(b); d('-fflags','+genpts','-r','10','-f',fmt if name=='mpeg4' else 'mpegvideo','-i',O+name+'.raw','-c','copy',O+name+'.mov'); print(name,b.count(b'secret'),os.path.getsize(O+name+'.mov'))
raw=d(*src[:3],'testsrc2=s=64x36:r=5:d=1','-c:v','png','-f','image2pipe','-'); b=b''
for x in raw.split(b'\x89PNG\r\n\x1a\n')[1:]:
    t=b'tEXtLocation\0a secret place'; c=struct.pack('>I',len(t)-4)+t+struct.pack('>I',zlib.crc32(t)); b+=b'\x89PNG\r\n\x1a\n'+x[:25]+c+x[25:]
open(O+'png.raw','wb').write(b); d('-r','5','-f','png_pipe','-i',O+'png.raw','-c','copy',O+'png.mov')
d(*snd,'-c:a','libvorbis' if 0 else 'vorbis','-strict','-2','-ac','2','-metadata','location=a secret place','-metadata','artist=a secret name',O+'v.ogg'); d(*src,'-i',O+'v.ogg','-map','0:v','-map','1:a','-c:v','ffv1','-c:a','copy',O+'vorbis.mkv')
for f in ('png.mov','vorbis.mkv','v.ogg'): print(f,open(O+f,'rb').read().count(b'secret'))

for f in os.listdir(sys.argv[2]):
    if f.startswith('notes-') and f.endswith(('.raw', '.ogg')): os.remove(os.path.join(sys.argv[2], f))
