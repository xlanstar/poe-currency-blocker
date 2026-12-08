"""SVG helpers shared by the brand-*.py boards (see docs/brand.md)."""
import math, re
MARK=re.search(r' d="([^"]+)"',open("docs/brand/mark.svg").read()).group(1)
OBS="#0E0D0C"; ASH="#26221E"; EMBER="#E8A33A"; SEAL="#C4472F"; BONE="#EFE7D8"; SMOKE="#8A8276"; LINE="#2E2A25"
SANS="Inter Display, Inter, Helvetica Neue, Arial, sans-serif"; MONO="Menlo, SF Mono, monospace"

def mark(x,y,size,fill):
    s=size/96
    return f'<use href="#mark" transform="translate({x} {y}) scale({s:.4f})" fill="{fill}"/>'
def label(n,t,dark=True):
    c=SMOKE if dark else "#6E6658"
    return (f'<text x="24" y="34" font-family="{MONO}" font-size="10.5" letter-spacing="1.6" fill="{c}">{n}</text>'
            f'<text x="54" y="34" font-family="{MONO}" font-size="10.5" letter-spacing="1.6" fill="{c}">{t.upper()}</text>')
def text(x,y,s,size,fill,family=SANS,weight=400,anchor="start",ls=0,extra=""):
    return f'<text x="{x}" y="{y}" font-family="{family}" font-size="{size}" font-weight="{weight}" fill="{fill}" text-anchor="{anchor}" letter-spacing="{ls}" {extra}>{s}</text>'
def panel(x,y,w,h,bg,body):
    return (f'<g transform="translate({x} {y})"><clipPath id="clip{x}-{y}"><rect width="{w}" height="{h}" rx="10"/></clipPath>'
            f'<g clip-path="url(#clip{x}-{y})"><rect width="{w}" height="{h}" fill="{bg}"/>{body}</g></g>')
def essence(w,h,size,y):
    """Tagline set on Bone, first baseline at y."""
    b=text(28,y,"Keep",size,OBS,weight=600,ls=-size/30)
    b+=f'<text x="28" y="{y+size*1.08:.1f}" font-family="{SANS}" font-size="{size}" font-weight="600" letter-spacing="{-size/30:.2f}" fill="{OBS}">the <tspan fill="#B8691A">roll.</tspan></text>'
    b+=text(28,h-26,"HOLD ⇧  ·  CRAFT  ·  STOP ON THE HIT",9.5,"#6E6658",MONO,ls=1.6)
    b+=mark(w-24-28,h-24-28+4,28,OBS)
    return b
def horizon(w,h,sunx,suny,radius):
    """Halftone ember sun over a dark ridge, drawn in a w×h panel."""
    b=f'<rect width="{w}" height="{h}" fill="url(#sky)"/>'
    dots=[]
    step=7
    for j in range(0,int(h)//step+2):
        for i in range(0,int(w)//step+2):
            px=i*step+(step/2 if j%2 else 0); py=j*step
            d=math.hypot(px-sunx,(py-suny)*1.15)
            v=max(0,1-d/radius)**1.6
            r=v*step*0.62
            if r>0.35: dots.append(f'<circle cx="{px:.1f}" cy="{py:.1f}" r="{r:.2f}"/>')
    b+=f'<g fill="{EMBER}">{"".join(dots)}</g>'
    b+=f'<g transform="scale({w/490:.4f} {h/352:.4f})">'
    b+='<path d="M0 262L38 236L70 248L112 210L150 232L188 196L214 214L246 182L276 208L318 226L352 204L392 236L430 222L490 250V352H0Z" fill="#090807"/>'
    b+='<path d="M0 292L60 276L120 288L200 266L280 286L360 270L430 284L490 274V352H0Z" fill="#050504"/></g>'
    b+=f'<rect width="{w}" height="{h}" fill="url(#scan)"/>'
    return b
def header(w,left,center,right):
    return (text(45,40,left,10.5,BONE,MONO,ls=2.4)
           +text(w/2,40,center,10.5,SMOKE,MONO,anchor="middle",ls=2.4)
           +text(w-45,40,right,10.5,SMOKE,MONO,anchor="end",ls=2.4))

DEFS=f'''
<path id="mark" d="{MARK}" fill-rule="evenodd"/>
<linearGradient id="ember" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#F6C66A"/><stop offset="0.55" stop-color="#E8A33A"/><stop offset="1" stop-color="#C0731F"/></linearGradient>
<radialGradient id="coverGlow" cx="0.5" cy="0.38" r="0.6"><stop offset="0" stop-color="#E8A33A" stop-opacity="0.16"/><stop offset="1" stop-color="#E8A33A" stop-opacity="0"/></radialGradient>
<linearGradient id="sky" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#0B0A09"/><stop offset="0.75" stop-color="#2A1A0D"/><stop offset="1" stop-color="#3A220E"/></linearGradient>
<pattern id="scan" width="4" height="4" patternUnits="userSpaceOnUse"><rect width="4" height="1.4" fill="#000" opacity="0.35"/></pattern>
<filter id="soft" x="-30%" y="-30%" width="160%" height="160%" color-interpolation-filters="sRGB"><feGaussianBlur stdDeviation="10"/></filter>
<filter id="grain" x="0" y="0" width="100%" height="100%" color-interpolation-filters="sRGB"><feTurbulence type="fractalNoise" baseFrequency="0.85" numOctaves="2" seed="3"/><feColorMatrix values="0 0 0 0 1  0 0 0 0 1  0 0 0 0 1  0 0 0 0.8 0"/></filter>
'''
def board(path,w,h,body,defs=""):
    open(path,'w').write(f'''<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}">
<defs>{DEFS}{defs}</defs>
<rect width="{w}" height="{h}" fill="#141210"/>
{body}
<rect width="{w}" height="{h}" filter="url(#grain)" opacity="0.035"/>
</svg>
''')
