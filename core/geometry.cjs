'use strict';
// Local procedural geometry; no external model generation or asset IDs.
function number(v, min, max, fallback) {
  if (v == null) return fallback;
  if (typeof v !== 'number' || !Number.isFinite(v) || v < min || v > max) throw Error('Dimension hors limites : ' + v);
  return v;
}
function vec(v, fallback=[0,0,0], max=10000) {
  if (v == null) return fallback;
  if (!Array.isArray(v)||v.length!==3||v.some(x=>typeof x!=='number'||!Number.isFinite(x)||Math.abs(x)>max)) throw Error('Vecteur invalide');
  return v;
}
const palette = {
  modern: {wall:[0.76,0.77,0.72], trim:[0.19,0.22,0.24], glass:[0.32,0.63,0.73], roof:[0.39,0.42,0.40]},
  tropical: {wall:[0.88,0.80,0.65], trim:[0.27,0.34,0.32], glass:[0.36,0.67,0.70], roof:[0.55,0.31,0.23]},
  industrial: {wall:[0.51,0.55,0.57], trim:[0.18,0.23,0.26], glass:[0.39,0.58,0.63], roof:[0.22,0.25,0.27]}
};
function building(a={}) {
  const w=number(a.width,12,120,40), d=number(a.depth,12,120,28), floors=number(a.floors,1,6,2), h=number(a.floorHeight,8,18,11);
  if (!Number.isInteger(floors)) throw Error('Le nombre d’étages doit être entier');
  const o=vec(a.origin), p=palette[a.style||'modern']; if (!p) throw Error('Style inconnu');
  const out=[]; const box=(name,x,y,z,sx,sy,sz,color,material='Concrete', transparency=0, collidable=true)=>out.push({name,position:[x+o[0],y+o[1],z+o[2]],size:[sx,sy,sz],color,material,transparency,collidable});
  box('Dalle',0,0.25,0,w+2,0.5,d+2,p.roof);
  const bayCount=Math.max(2,Math.floor(w/9)), bay=w/bayCount;
  for(let f=0;f<floors;f++){
    const y=f*h;
    box('Plancher '+(f+1),0,y+0.5,0,w,0.65,d,p.wall);
    box('Mur arrière',0,y+h/2,d/2,w,h,0.6,p.wall);
    box('Mur gauche',-w/2,y+h/2,0,0.6,h,d,p.wall);
    box('Mur droit',w/2,y+h/2,0,0.6,h,d,p.wall);
    box('Bandeau façade',0,y+h-0.8,-d/2,w,1.6,0.72,p.wall);
    for(let i=0;i<bayCount;i++){
      const left=-w/2+i*bay;
      const isEntry=f===0&&i===Math.floor((bayCount-1)/2);
      box('Pilier',left+0.2,y+h/2,-d/2,0.45,h,0.85,p.trim,'Metal');
      const cx=left+bay/2, clear=bay-0.9;
      if(!isEntry){
        box('Allège',cx,y+1.6,-d/2,clear,2.1,0.65,p.wall);
        box('Vitrage',cx,y+(h+1.1)/2,-d/2+0.12,clear,h-4.1,0.22,p.glass,'Glass',0.35);
        box('Montant fenêtre',cx,y+(h+1.1)/2,-d/2-0.05,0.13,h-4.1,0.25,p.trim,'Metal');
      }else{
        const entryWidth=Math.min(5,clear-0.8), side=(clear-entryWidth)/2;
        if(side>0.15) for(const sign of [-1,1]) box('Imposte latérale',cx+sign*(entryWidth/2+side/2),y+3.1,-d/2,side,5.1,0.25,p.glass,'Glass',0.30);
        box('Linteau entrée',cx,y+6.9,-d/2,clear,1.1,0.75,p.trim,'Metal');
        box('Cadre haut entrée',cx,y+5.9,-d/2,entryWidth,0.2,0.35,p.trim,'Metal');
        for(const sign of [-1,1]) box('Cadre porte',cx+sign*entryWidth/2,y+3.2,-d/2,0.18,5.6,0.35,p.trim,'Metal');
      }
    }
    box('Pilier droit',w/2-0.2,y+h/2,-d/2,0.45,h,0.85,p.trim,'Metal');
    // Horizontal trim and an actual ceiling slab.
    box('Corniche',0,y+h,-d/2-0.14,w+0.6,0.44,1,p.trim,'Metal');
  }
  box('Toiture',0,floors*h+0.35,0,w+1,0.7,d+1,p.roof);
  box('Acrotère arrière',0,floors*h+1,d/2,w,1,0.35,p.wall);
  for(const s of [-1,1]) box('Acrotère latéral',s*w/2,floors*h+1,0,0.35,1,d,p.wall);
  box('Auvent entrée',0,7.3,-d/2-2,w*0.55,0.5,4.6,p.trim,'Metal');
  for(const sign of [-1,1]) box('Poteau auvent',sign*w*0.23,3.8,-d/2-3.5,0.42,7,0.42,p.trim,'Metal');
  return {name: String(a.name||'Bâtiment Forge').slice(0,70), parts:out};
}
function road(a={}) {
  const len=number(a.length,12,400,80), w=number(a.width,8,44,20), o=vec(a.origin);
  const parts=[]; const box=(name,x,y,z,sx,sy,sz,color,material='Concrete')=>parts.push({name,position:[o[0]+x,o[1]+y,o[2]+z],size:[sx,sy,sz],color,material});
  box('Chaussée',0,0.15,0,w,0.3,len,[0.17,0.18,0.19],'Asphalt');
  for(const s of [-1,1]){
    box('Trottoir',s*(w/2+2),0.3,0,4,0.6,len,[0.65,0.66,0.65]);
    box('Bordure',s*(w/2+0.1),0.4,0,0.2,0.18,len,[0.83,0.83,0.80]);
    box('Ligne de rive',s*(w/2-0.7),0.32,0,0.12,0.035,len,[0.93,0.93,0.90],'SmoothPlastic');
  }
  for(let z=-len/2+3;z<=len/2-3;z+=7) box('Marquage central',0,0.32,z,0.16,0.035,3,[0.94,0.81,0.25],'SmoothPlastic');
  return {name:'Route Forge',parts};
}
module.exports={building,road,vec,number};
