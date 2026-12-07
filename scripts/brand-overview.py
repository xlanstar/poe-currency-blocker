"""Draws docs/brand/overview.svg from mark.svg and the app icon. Run via render-brand.sh."""
import math, re
MARK=re.search(r' d="([^"]+)"',open("docs/brand/mark.svg").read()).group(1)
OBS="#0E0D0C"; ASH="#26221E"; EMBER="#E8A33A"; SEAL="#C4472F"; BONE="#EFE7D8"; SMOKE="#8A8276"; LINE="#2E2A25"
SANS="Inter Display, Inter, Helvetica Neue, Arial, sans-serif"; MONO="Menlo, SF Mono, monospace"
W,H=490,352; XS=[45,555,1065]; YS=[64,436,808]

icon_src=open('crates/pcb-app/resources/icons/icon.svg').read()
icon_body=re.search(r'<svg[^>]*>(.*)</svg>',icon_src,re.S).group(1)
icon_body=re.sub(r'id="(\w+)"',r'id="i-\1"',icon_body)
icon_body=re.sub(r'url\(#(\w+)\)',r'url(#i-\1)',icon_body)

def mark(x,y,size,fill):
    s=size/96
    return f'<use href="#mark" transform="translate({x} {y}) scale({s:.4f})" fill="{fill}"/>'
def icon(x,y,size):
    return f'<use href="#icon" x="{x}" y="{y}" width="{size}" height="{size}"/>'
def label(n,t,dark=True):
    c=SMOKE if dark else "#6E6658"
    return (f'<text x="24" y="34" font-family="{MONO}" font-size="10.5" letter-spacing="1.6" fill="{c}">{n}</text>'
            f'<text x="54" y="34" font-family="{MONO}" font-size="10.5" letter-spacing="1.6" fill="{c}">{t.upper()}</text>')
def text(x,y,s,size,fill,family=SANS,weight=400,anchor="start",ls=0,extra=""):
    return f'<text x="{x}" y="{y}" font-family="{family}" font-size="{size}" font-weight="{weight}" fill="{fill}" text-anchor="{anchor}" letter-spacing="{ls}" {extra}>{s}</text>'

panels=[]
def panel(i,bg,body):
    x,y=XS[i%3],YS[i//3]
    panels.append(f'<g transform="translate({x} {y})"><g clip-path="url(#clip)"><rect width="{W}" height="{H}" fill="{bg}"/>{body}</g></g>')

# 01 Logo cover
b=f'<rect width="{W}" height="{H}" fill="url(#coverGlow)"/>'
b+=mark(W/2-52,86,104,"url(#ember)")
b+=text(W/2,248,"Currency Blocker",32,BONE,weight=600,anchor="middle",ls=-0.6)
b+=text(W/2,276,"FOR PATH OF EXILE",10,SMOKE,MONO,anchor="middle",ls=3.2)
b+=label("01","Logo")
panel(0,OBS,b)

# 02 Construction
s=2.75; cx,cy=W/2,H/2+10; ox,oy=cx-48*s,cy-48*s
sw=lambda px: px/s
g=f'<g transform="translate({ox} {oy}) scale({s})" fill="none">'
g+=f'<circle cx="48" cy="48" r="44" stroke="{SMOKE}" stroke-width="{sw(0.8)}" stroke-dasharray="{sw(3)} {sw(3)}"/>'
for a in (45,135):
    r=math.radians(a); dx,dy=60*math.cos(r),60*math.sin(r)
    g+=f'<line x1="{48-dx:.2f}" y1="{48-dy:.2f}" x2="{48+dx:.2f}" y2="{48+dy:.2f}" stroke="{LINE}" stroke-width="{sw(1)}"/>'
for yy in (29,40,44,66):
    g+=f'<line x1="-10" y1="{yy}" x2="100" y2="{yy}" stroke="{LINE}" stroke-width="{sw(1)}"/>'
g+=f'<line x1="48" y1="-8" x2="48" y2="104" stroke="{LINE}" stroke-width="{sw(1)}"/>'
g+=f'<path d="{MARK}" fill-rule="evenodd" stroke="{EMBER}" stroke-width="{sw(1.4)}"/>'
g+=f'<path d="M37 29L26 40M59 29L70 40" stroke="{EMBER}" stroke-width="{sw(2.4)}" stroke-opacity="0.35"/>'
for (px,py) in [(37,29),(59,29),(70,40),(26,40),(26,44),(70,44),(48,66)]:
    g+=f'<circle cx="{px}" cy="{py}" r="{sw(2.6)}" fill="{OBS}" stroke="{BONE}" stroke-width="{sw(1)}"/>'
g+='</g>'
b=g
for yy,t in ((29,"TABLE"),(42,"STOP LINE"),(66,"POINT")):
    b+=text(ox+104*s,oy+yy*s+3,t,8.5,EMBER if yy==42 else SMOKE,MONO,ls=1.4)
b+=text(24,H-24,"STOP OCTAGON  ×  CUT GEM  ·  ALL EDGES 45°",9,SMOKE,MONO,ls=1.4)
b+=label("02","Construction")
panel(1,OBS,b)

# 03 Digital application (app window)
wx,wy,ww,wh=40,60,410,256
b=f'<rect x="{wx}" y="{wy+10}" width="{ww}" height="{wh}" rx="12" fill="#000" opacity="0.35" filter="url(#soft)"/>'
b+=f'<rect x="{wx}" y="{wy}" width="{ww}" height="{wh}" rx="12" fill="#171513" stroke="{LINE}"/>'
b+=f'<path d="M{wx} {wy+34}H{wx+ww}" stroke="{LINE}"/>'
for k,c in enumerate(("#4A433B","#4A433B","#4A433B")):
    b+=f'<circle cx="{wx+18+k*16}" cy="{wy+17}" r="5" fill="{c}"/>'
b+=mark(wx+66,wy+10,14,EMBER)
b+=text(wx+86,wy+21.5,"Currency Blocker",11,BONE,weight=600)
b+=text(wx+20,wy+62,"PATTERN",9,SMOKE,MONO,ls=1.6)
b+=f'<rect x="{wx+20}" y="{wy+72}" width="{ww-96}" height="36" rx="8" fill="{OBS}" stroke="{EMBER}" stroke-opacity="0.55"/>'
b+=text(wx+34,wy+95,'"maximum life|attack speed"',11.5,BONE,MONO)
b+=f'<rect x="{wx+ww-64}" y="{wy+78}" width="44" height="24" rx="12" fill="{EMBER}"/><circle cx="{wx+ww-32}" cy="{wy+90}" r="9" fill="{OBS}"/>'
b+=text(wx+20,wy+138,"RECENT",9,SMOKE,MONO,ls=1.6)
for k,(t,fav) in enumerate((('"maximum life|attack speed"',True),('"+# to level of all" "!of the"',False))):
    yy=wy+148+k*32
    b+=f'<rect x="{wx+20}" y="{yy}" width="{ww-40}" height="26" rx="6" fill="#1F1C19" stroke="{EMBER if k==0 else LINE}" stroke-opacity="{0.4 if k==0 else 1}"/>'
    b+=text(wx+32,yy+17,t,10.5,"#CFC6B6",MONO)
    if fav: b+=f'<path transform="translate({wx+ww-40} {yy+13}) scale(0.55)" d="M0-10L2.9-3.1L10-3.1L4.3 1.3L6.5 8.6L0 4.2L-6.5 8.6L-4.3 1.3L-10-3.1L-2.9-3.1Z" fill="{EMBER}"/>'
b+=f'<path d="M{wx} {wy+wh-34}H{wx+ww}" stroke="{LINE}"/>'
b+=f'<circle cx="{wx+24}" cy="{wy+wh-17}" r="4" fill="{EMBER}"/>'
b+=text(wx+36,wy+wh-13,"Matched, clicks blocked until Shift is released",10.5,EMBER)
b+=label("03","Digital — App")
panel(2,"#1A1815",b)

# 04 Essence
b=text(28,180,"Keep",76,OBS,weight=600,ls=-2.5)
b+=f'<text x="28" y="262" font-family="{SANS}" font-size="76" font-weight="600" letter-spacing="-2.5" fill="{OBS}">the <tspan fill="#B8691A">roll.</tspan></text>'
b+=text(28,H-26,"HOLD ⇧  ·  CRAFT  ·  STOP ON THE HIT",9.5,"#6E6658",MONO,ls=1.6)
b+=mark(W-24-28,H-24-28+4,28,OBS)
b+=label("04","Essence",dark=False)
panel(3,BONE,b)

# 05 Color
sw_=[("Obsidian","#0E0D0C",110,BONE),("Ember","#E8A33A",110,OBS),("Seal","#C4472F",70,BONE),("Ash","#26221E",70,BONE),("Bone","#EFE7D8",70,OBS)]
b=""; x=24
for n,c,wd,tc in sw_:
    b+=f'<rect x="{x}" y="64" width="{wd}" height="232" rx="6" fill="{c}" stroke="{LINE}"/>'
    b+=text(x+10,272,n.upper(),9,tc,MONO,ls=1.2)
    b+=text(x+10,286,c,9,tc,MONO,extra='opacity="0.7"')
    x+=wd+3
b+=text(24,H-24,"EMBER CARRIES THE SYSTEM  ·  SEAL = ERRORS ONLY",9,SMOKE,MONO,ls=1.4)
b+=label("05","Color")
panel(4,OBS,b)

# 06 Typography
b=text(20,224,"Aa",168,BONE,weight=600,ls=-8)
b+=text(256,120,"Inter Display",22,BONE,weight=600,ls=-0.4)
b+=text(256,140,"WORDMARK · HEADINGS",9,SMOKE,MONO,ls=1.4)
b+=f'<path d="M256 162H466" stroke="{LINE}"/>'
b+=text(256,196,"Menlo",20,EMBER,MONO)
b+=text(256,216,"PATTERNS · LABELS · CLI",9,SMOKE,MONO,ls=1.4)
b+=text(24,H-52,"ABCDEFGHIJKLMNOPQRSTUVWXYZ",13,"#B8AF9F",weight=500,ls=3)
b+=text(24,H-26,'0123456789  "!|#+"  ⇧',12,SMOKE,MONO,ls=2)
b+=label("06","Typography")
panel(5,"#161411",b)

# 07 Physical: Shift keycap
kx,ky,kw,kh=70,104,350,150
b=f'<ellipse cx="{W/2}" cy="{ky+kh+22}" rx="190" ry="16" fill="#000" opacity="0.55" filter="url(#soft)"/>'
b+=f'<rect x="{kx}" y="{ky}" width="{kw}" height="{kh}" rx="22" fill="url(#capSide)"/>'
b+=f'<rect x="{kx+16}" y="{ky+8}" width="{kw-32}" height="{kh-38}" rx="16" fill="url(#capTop)" stroke="#3A342D" stroke-width="1"/>'
b+=f'<path d="M{kx+30} {ky+10}H{kx+kw-30}" stroke="#fff" stroke-opacity="0.08" stroke-width="2"/>'
b+=text(kx+38,ky+48,"⇧",22,BONE,SANS)
b+=text(kx+38,ky+92,"shift",15,"#CFC6B6",SANS,weight=500,ls=0.4)
b+=mark(kx+kw-38-46,ky+28,46,"url(#ember)")
b+=text(24,H-24,"LIMITED KEYCAP  ·  PBT DYE-SUB  ·  EMBER LEGEND",9,SMOKE,MONO,ls=1.4)
b+=label("07","Application — Keycap")
panel(6,"url(#keyBg)",b)

# 08 Image direction: halftone ember over ridge
b=f'<rect width="{W}" height="{H}" fill="url(#sky)"/>'
sunx,suny=W*0.58,196
dots=[]
step=7
for j in range(0,H//step+2):
    for i in range(0,W//step+2):
        px=i*step+(step/2 if j%2 else 0); py=j*step
        d=math.hypot(px-sunx,(py-suny)*1.15)
        v=max(0,1-d/230)**1.6
        r=v*step*0.62
        if r>0.35: dots.append(f'<circle cx="{px:.1f}" cy="{py:.1f}" r="{r:.2f}"/>')
b+=f'<g fill="{EMBER}">{"".join(dots)}</g>'
ridge="M0 262L38 236L70 248L112 210L150 232L188 196L214 214L246 182L276 208L318 226L352 204L392 236L430 222L490 250V352H0Z"
b+=f'<path d="{ridge}" fill="#090807"/>'
b+=f'<path d="M0 292L60 276L120 288L200 266L280 286L360 270L430 284L490 274V352H0Z" fill="#050504"/>'
b+=f'<rect width="{W}" height="{H}" fill="url(#scan)"/>'
b+=mark(W-24-22,H-24-22,22,BONE)
b+=text(24,H-28,"Ember in the dark.",15,BONE,weight=500)
b+=label("08","Image direction")
panel(7,"#0B0A09",b)

# 09 System detail
b=f'<rect x="24" y="62" width="{W-48}" height="44" rx="8" fill="#141210" stroke="{LINE}"/>'
b+=f'<text x="40" y="89" font-family="{MONO}" font-size="11.5" fill="{BONE}"><tspan fill="{EMBER}">$</tspan> pcb \'"maximum life|attack speed" "!of the"\'</text>'
chips=[("Matched",EMBER,EMBER,True),("Passed",SMOKE,LINE,False),("Unlocked",BONE,LINE,False),("Error",SEAL,SEAL,False)]
x=24
for t,dc,bc,filled in chips:
    wd=34+len(t)*7.2
    b+=f'<rect x="{x}" y="126" width="{wd}" height="28" rx="14" fill="{dc if filled else "none"}" fill-opacity="{0.14 if filled else 0}" stroke="{bc}" stroke-opacity="{0.8 if filled else 1}"/>'
    b+=f'<circle cx="{x+15}" cy="140" r="3.5" fill="{dc}"/>'
    b+=text(x+25,144,t,11,BONE if dc!=SMOKE else "#B8AF9F",weight=500)
    x+=wd+10
x=24
for sz in (96,64,40,24,16):
    b+=icon(x,H-40-sz,sz); x+=sz+18
x+=6
for sz in (40,24,16):
    b+=mark(x,H-40-sz,sz,EMBER); x+=sz+16
b+=text(24,H-22,"APP ICON  1024 → 16   ·   MARK",9,SMOKE,MONO,ls=1.4)
b+=label("09","System detail")
panel(8,OBS,b)

defs=f'''
<path id="mark" d="{MARK}" fill-rule="evenodd"/>
<symbol id="icon" viewBox="0 0 1024 1024">{icon_body}</symbol>
<clipPath id="clip"><rect width="{W}" height="{H}" rx="10"/></clipPath>
<linearGradient id="ember" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#F6C66A"/><stop offset="0.55" stop-color="#E8A33A"/><stop offset="1" stop-color="#C0731F"/></linearGradient>
<radialGradient id="coverGlow" cx="0.5" cy="0.38" r="0.6"><stop offset="0" stop-color="#E8A33A" stop-opacity="0.16"/><stop offset="1" stop-color="#E8A33A" stop-opacity="0"/></radialGradient>
<linearGradient id="sky" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#0B0A09"/><stop offset="0.75" stop-color="#2A1A0D"/><stop offset="1" stop-color="#3A220E"/></linearGradient>
<pattern id="scan" width="4" height="4" patternUnits="userSpaceOnUse"><rect width="4" height="1.4" fill="#000" opacity="0.35"/></pattern>
<linearGradient id="capSide" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#24201C"/><stop offset="1" stop-color="#0F0D0B"/></linearGradient>
<linearGradient id="capTop" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#3A342D"/><stop offset="1" stop-color="#231F1B"/></linearGradient>
<radialGradient id="keyBg" cx="0.5" cy="0.4" r="0.75"><stop offset="0" stop-color="#2A2520"/><stop offset="1" stop-color="#0E0D0C"/></radialGradient>
<filter id="soft" x="-30%" y="-30%" width="160%" height="160%" color-interpolation-filters="sRGB"><feGaussianBlur stdDeviation="10"/></filter>
<filter id="grain" x="0" y="0" width="100%" height="100%" color-interpolation-filters="sRGB"><feTurbulence type="fractalNoise" baseFrequency="0.85" numOctaves="2" seed="3"/><feColorMatrix values="0 0 0 0 1  0 0 0 0 1  0 0 0 0 1  0 0 0 0.8 0"/></filter>
'''
head=(text(45,40,"POE CURRENCY BLOCKER",10.5,BONE,MONO,ls=2.4)
     +text(800,40,"IDENTITY SYSTEM",10.5,SMOKE,MONO,anchor="middle",ls=2.4)
     +text(1555,40,"KEEP THE ROLL — 2026",10.5,SMOKE,MONO,anchor="end",ls=2.4))
svg=f'''<svg xmlns="http://www.w3.org/2000/svg" width="1600" height="1200" viewBox="0 0 1600 1200">
<defs>{defs}</defs>
<rect width="1600" height="1200" fill="#141210"/>
{head}
{''.join(panels)}
<rect width="1600" height="1200" filter="url(#grain)" opacity="0.035"/>
</svg>
'''
open('docs/brand/overview.svg','w').write(svg)
