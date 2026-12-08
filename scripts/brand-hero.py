"""Draws docs/brand/hero.svg (README banner) around app.png. Run via render-brand.sh."""
from brand import *
CW,CH=1200,628; Y=64; LW=400; RX=465; RW,RH=690,520

# Logo cover
b=f'<rect width="{LW}" height="280" fill="url(#coverGlow)"/>'
b+=mark(LW/2-44,60,88,"url(#ember)")
b+=text(LW/2,200,"Currency Blocker",34,BONE,weight=600,anchor="middle",ls=-0.6)
b+=text(LW/2,226,"FOR PATH OF EXILE",10,SMOKE,MONO,anchor="middle",ls=3.2)
b+=label("01","Logo")
body=panel(45,Y,LW,280,OBS,b)

# Essence
body+=panel(45,Y+300,LW,220,BONE,essence(LW,220,50,104)+label("02","Essence",dark=False))

# App over the ember horizon, CLI in front
ax,ay,aw,ah=182,56,460,401
b=horizon(RW,RH,150,250,280)
b+=f'<rect x="{ax}" y="{ay+16}" width="{aw}" height="{ah}" rx="12" fill="#000" opacity="0.6" filter="url(#soft)"/>'
b+=f'<image href="app.png" x="{ax}" y="{ay}" width="{aw}" height="{ah}"/>'
tx,ty,tw,th=32,362,360,58
b+=f'<rect x="{tx}" y="{ty+12}" width="{tw}" height="{th}" rx="10" fill="#000" opacity="0.6" filter="url(#soft)"/>'
b+=f'<rect x="{tx}" y="{ty}" width="{tw}" height="{th}" rx="10" fill="#141210" stroke="{LINE}"/>'
b+=f'<path d="M{tx} {ty+26}H{tx+tw}" stroke="{LINE}"/>'
for k in range(3):
    b+=f'<circle cx="{tx+16+k*14}" cy="{ty+13}" r="4" fill="#4A433B"/>'
b+=text(tx+tw/2,ty+17,"pcb",10,SMOKE,MONO,anchor="middle",ls=1.4)
b+=f'<text x="{tx+16}" y="{ty+45}" font-family="{MONO}" font-size="12" fill="{BONE}"><tspan fill="{EMBER}">$</tspan> pcb \'"maximum life|attack speed"\'</text>'
b+=text(RW-24,RH-24,"MACOS  ·  WINDOWS  ·  LINUX",9,SMOKE,MONO,anchor="end",ls=1.4)
b+=label("03","App + CLI")
body+=panel(RX,Y,RW,RH,"#0B0A09",b)

board('docs/brand/hero.svg',CW,CH,header(CW,"POE CURRENCY BLOCKER","SHIFT-CLICK CRAFTING GUARD","KEEP THE ROLL")+body)
