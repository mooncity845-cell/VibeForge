// Read the transparent render before compositing. A dark material must
// not be mistaken for an empty pixel on a dark background.
export function measureView(rgba, w, h) {
  let n=0, left=w, top=h, right=-1, bottom=-1, dark=0, bright=0;
  let sum=0, sum2=0;
  for(let i=0;i<rgba.length;i+=4){
    if(rgba[i+3]<16)continue;
    const j=i>>2, x=j%w, y=(j/w)|0;
    left=Math.min(x,left);right=Math.max(x,right);
    top=Math.min(y,top);bottom=Math.max(y,bottom);
    const l=0.2126*rgba[i]+0.7152*rgba[i+1]+0.0722*rgba[i+2];
    sum+=l;sum2+=l*l;n++;
    if(l<14)dark++;
    if(l>246)bright++;
  }
  if(!n)return {coverage:0,flags:["empty render"]};
  const coverage=+(100*n/(w*h)).toFixed(2);
  const spread=Math.sqrt(Math.max(0,sum2/n-(sum/n)**2));
  const edge=Math.min(left,top,w-right-1,h-bottom-1);
  const flags=[];
  if(edge<2)flags.push("touches frame");
  if(coverage<3)flags.push("small silhouette");
  if(dark/n>.6)flags.push("mostly dark");
  if(bright/n>.6)flags.push("highlights dominate");
  if(spread<9)flags.push("low luminance variation");
  return {coverage,marginPx:edge,meanLuma:Math.round(sum/n),spread:Math.round(spread),flags};
}
