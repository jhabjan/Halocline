// HALOCLINE - every pass lives in this file, selected by "#define P n"
// 0 noise  1 waves  2 sky  3 light map  4 scene  5 temporal resolve  6 final grade
uniform vec4 U[20];
uniform sampler2D TN,TW,TS,TL,TA,TB,TT;
out vec4 O;

#define T U[0].x
#define BEAT U[0].y
#define RES U[0].zw
#define CP U[1].xyz
#define FOV U[1].w
#define CR U[2].xyz
#define CU U[3].xyz
#define CF U[4].xyz
#define FOCUS U[2].w
#define APER U[3].w
#define EXPO U[4].w
#define KD U[5].xyz
#define SEA U[5].w
#define SCALE U[10].x
#define JIT U[10].yz
#define FRAME U[10].w
#define AWAKE U[11].x
#define PULSE U[11].y
#define RISE U[11].z
#define FOG U[11].w
#define LAMP U[12].w
#define SPH U[14].xyz
#define SPR U[14].w
#define KC U[16].xyz
#define SUN U[17].xyz
#define SKYG U[17].w
#define CLOUD U[15].x

const float PI=3.14159265;
float sat(float x){return clamp(x,0.,1.);}
float h1(float n){return fract(sin(n)*43758.5453);}
float h2(vec2 p){vec3 q=fract(vec3(p.xyx)*.1031);q+=dot(q,q.yzx+33.33);return fract((q.x+q.y)*q.z);}
mat2 rot(float a){float c=cos(a),s=sin(a);return mat2(c,-s,s,c);}

#if P==0
// tileable gradient + cellular noise, everything textured in the demo comes from this
vec2 g2(vec2 i,float f,float s){i=mod(i,f);float a=6.2832*h2(i+s);return vec2(cos(a),sin(a));}
float pn(vec2 p,float f,float s){p*=f;vec2 i=floor(p),u=p-i,w=u*u*u*(u*(u*6.-15.)+10.),e=vec2(1,0);
 return mix(mix(dot(g2(i,f,s),u),dot(g2(i+e,f,s),u-e),w.x),mix(dot(g2(i+e.yx,f,s),u-e.yx),dot(g2(i+1.,f,s),u-1.),w.x),w.y);}
float wo(vec2 p,float f){p*=f;vec2 i=floor(p);float d=9.;
 for(int y=-1;y<2;y++)for(int x=-1;x<2;x++){vec2 c=i+vec2(x,y),m=mod(c,f);vec2 q=c+vec2(h2(m+7.),h2(m+19.))-p;d=min(d,dot(q,q));}
 return sqrt(d);}
void main(){vec2 p=gl_FragCoord.xy/512.;float a=0.,b=0.,w=.5,f=4.;
 for(int i=0;i<7;i++){a+=w*pn(p,f,float(i)*17.);b+=w*pn(p,f,float(i)*31.+5.);w*=.52;f*=2.;}
 O=vec4(.5+a,h2(gl_FragCoord.xy),wo(p,24.)*.6+wo(p,60.)*.4,.5+b);}
#endif

#if P==1
// 60 directional wave trains, tileable over 64 m. rgb=height,slope  a=slope^2 (used for glitter)
void main(){vec2 p=gl_FragCoord.xy/512.;vec4 r=vec4(0);
 for(int i=0;i<60;i++){float f=float(i),m=1.6*exp2(f*.095),a=.75+(h1(f+.3)-.5)*(1.3+f*.03);
  vec2 k=floor(m*vec2(sin(a),cos(a))+.5);float q=length(k);if(q<.5)continue;
  k*=6.28318/64.;q=length(k);
  float ph=dot(k,p*64.)-sqrt(9.81*q)*T+h1(f*3.7)*6.283,A=.052*pow(q,-1.12),e=exp(cos(ph)-1.);
  r.x+=A*(e*1.6-.74);r.yz-=A*1.6*e*sin(ph)*k;}
 r.w=dot(r.yz,r.yz);O=r;}
#endif

#if P==2
// single scattering atmosphere with ozone, valid below the horizon as well (twilight)
float hit(vec3 o,vec3 d,float r){float b=dot(o,d),c=dot(o,o)-r*r,h=b*b-c;return h<0.?-1.:-b+sqrt(h);}
vec3 dens(float h){return vec3(exp(-h/8.),exp(-h/1.2),max(0.,1.-abs(h-25.)/15.));}
const vec3 bR=vec3(5.8,13.5,33.1)*1e-3,bO=vec3(1.1,3.3,.14)*1e-3;
void main(){vec2 u=gl_FragCoord.xy/vec2(384,192);float a=u.x*2.*PI,y=u.y*u.y;vec3 d=vec3(cos(a)*sqrt(1.-y*y),y+.002,sin(a)*sqrt(1.-y*y));
 vec3 o=vec3(0,6371.3,0),c=vec3(0),od=vec3(0),s=SUN;float L=hit(o,d,6471.),mu=dot(d,s),pt=0.;
 float pr=.0597*(1.+mu*mu),g=.78,pm=.1194*(1.-g*g)*(1.+mu*mu)/((2.+g*g)*pow(1.+g*g-2.*g*mu,1.5));
 for(int i=0;i<24;i++){float t1=(float(i)+1.)/24.;t1*=t1*L;float dt=t1-pt;vec3 p=o+d*(pt+dt*.5);pt=t1;
  float h=length(p)-6371.;vec3 n=dens(h);od+=n*dt;
  float b=dot(p,s),cl=sqrt(max(0.,dot(p,p)-b*b));
  float sh=b>0.?1.:smoothstep(6365.,6385.,cl);
  if(sh>0.){float M=hit(p,s,6471.);vec3 q=vec3(0);float pj=0.;
   for(int j=0;j<8;j++){float tj=(float(j)+1.)/8.;tj*=tj*M;q+=dens(max(0.,length(p+s*(pj+tj)*.5)-6371.))*(tj-pj);pj=tj;}
   vec3 v=od+q,x=exp(-(bR*v.x+.0044*v.y+bO*v.z));
   c+=sh*x*dt*(n.x*bR*(pr+.03)+n.y*.004*(pm+.02));}}
 c=mix(c,dot(c,vec3(.3,.5,.2))*vec3(.72,.92,1.35),.55*smoothstep(.0,-.05,s.y)); // eyes lose red in the dark
 O=vec4(c*22.*SKYG+vec3(.006,.011,.022)*(.4+y),1);}
#endif

#if P>2 && P<5
float box(vec3 p,vec3 b){p=abs(p)-b;return length(max(p,0.))+min(max(p.x,max(p.y,p.z)),0.);}
float box2(vec2 p,vec2 b){p=abs(p)-b;return length(max(p,0.))+min(max(p.x,p.y),0.);}
float cap(vec3 p,vec3 a,vec3 b,float r){p-=a;b-=a;return length(p-b*sat(dot(p,b)/dot(b,b)))-r;}
float smin(float a,float b,float k){float h=max(k-abs(a-b),0.)/k;return min(a,b)-h*h*k*.25;}

// the temple. portal at z=0 facing -z, oculus at z=120
float temple(vec3 p){
 float x=abs(p.x);vec3 c=vec3(0,18,60);
 float bd=box(p-c,vec3(40,37,67));if(bd>12.)return bd+1.;
 float z=p.z,zi=clamp(floor(z/9.+.5),1.,12.)*9.,zc=z-zi;
 float d=box(p-vec3(0,12,61),vec3(21,16,59));
 d=min(d,box(p-vec3(0,18,0),vec3(33,33,4)));
 d=min(d,box(p-vec3(0,9,120),vec3(25,24,3)));
 d=min(d,box(vec3(x-23.,p.y-10.,zc),vec3(2.5,13.,.8)));
 d=max(d,-box(p-vec3(0,8,60),vec3(16,14,57)));
 float r=length(p.xy);
 d=max(d,-max(r-15.5,abs(z)-5.));
 d=max(d,-max(r-18.,abs(z+4.)-1.6));
 d=max(d,-max(r-16.8,abs(z+4.)-3.2));
 float q=length(p.xy-vec2(0,9));
 d=max(d,-max(q-7.,abs(z-120.)-6.));
 d=max(d,-max(q-8.2,abs(z-117.)-1.));
 float zs=z-(clamp(floor(z/9.),1.,11.)*9.+4.5);
 d=max(d,-box(vec3(x-19.,p.y-10.,zs),vec3(5.,8.,.8)));
 d=max(d,-box(vec3(x,p.y-25.,zs),vec3(6.5,6.,.75)));
 float k=box2(vec2(x-9.5,zc),vec2(.8,1.5));
 k=max(k,-box2(vec2(x-9.5,abs(zc)-1.5),vec2(.28,.22)));
 k=min(k,box(vec3(x,p.y-21.4,zc),vec3(16.,1.2,.9)));
 k=min(k,box(vec3(x-9.5,p.y-.2,zc),vec3(1.5,.7,2.2)));
 return min(d,max(k,p.y-23.));}
// outlying pylons in the sea
float pylons(vec3 p){float i=clamp(floor(-p.z/34.+.5),1.,6.),s=sign(p.x);vec3 q=p-vec3(s*27.,0,-34.*i);
 float r=h1(i*7.+s*3.);q.xy=rot((r-.5)*.09)*q.xy;q.zy=rot((h1(r*91.)-.5)*.1)*q.zy;
 float d=box(q-vec3(0,-4,0),vec3(2.1,20.-i*1.5+r*7.,2.1));
 d=max(d,-box(q-vec3(0,8.+r*4.,0),vec3(.35,9.,4.)));
 q=p-vec3(sign(p.x)*62.,0,38);q.x=q.x*sign(p.x);
 return min(d,box(q,vec3(5,26.+6.*sign(p.x),9)));}
#endif

#if P==3
float lm(vec3 p){return temple(p);}
void main(){vec2 u=gl_FragCoord.xy/512.-1.;vec3 f=KD,r=normalize(cross(f,vec3(.01,1,.02))),v=cross(r,f);
 vec3 o=vec3(0,15,58)+(r*u.x+v*u.y)*82.+f*120.,p;float t=0.,w=o.y/max(f.y,1e-3);
 for(int i=0;i<110;i++){float d=lm(o-f*t);if(d<.015||t>w)break;t+=d;}
 vec3 n=vec3(0,1,0);
 if(t<w){p=o-f*t;vec2 e=vec2(.03,0);float d=lm(p);n=normalize(vec3(lm(p+e.xyy),lm(p+e.yxy),lm(p+e.yyx))-d+1e-6);}else t=w;
 O=vec4(n,min(t,400.));}
#endif

#if P==4
uint SD;float rnd(){SD=SD*747796405u+2891336453u;uint w=((SD>>((SD>>28u)+4u))^SD)*277803737u;return float((w>>22u)^w)/4294967296.;}
vec3 bP,bN;float bC,bS;vec3 LP;   // boat pose, lantern position
float drops=0.;

float wv(vec2 p,float l){return textureLod(TW,p/64.,l).x;}
float calm(vec2 p){vec2 q=abs(p-vec2(0,60))-vec2(17,60);return smoothstep(-6.,22.,max(q.x,q.y));}
float sea(vec2 p,float l){float a=mix(.05,1.,calm(p))*SEA;vec2 q=mat2(.6,-.8,.8,.6)*p;
 return a*(wv(p,l)+.45*wv(q*2.7+9.,l+1.4));}

vec3 toBoat(vec3 p){p-=bP;p.y-=dot(p.xz,-bN.xz)*0.8;p.xz=mat2(bC,bS,-bS,bC)*p.xz;return p;}
vec2 boat(vec3 p){vec3 q=toBoat(p);float bd=length(q-vec3(0,.8,0))-3.;if(bd>1.5)return vec2(bd,2);
 float l=q.z/2.5,sh=q.y-.2*l*l*l*l;float w=.62*(1.-l*l)*(.8+.42*sh);
 float d=max(max((abs(q.x)-w)*.82,(abs(q.z)-2.5)),max(sh-.42,-.25-q.y+.2*l*l));
 float in_=max(max((abs(q.x)-w+.055)*.82,abs(q.z)-2.35),.02-sh);d=max(d,-in_);
 d=min(d,max(box(vec3(q.x,q.y-.27,abs(q.z+.35)-.75),vec3(.6,.025,.14)),(abs(q.x)-w)*.82));
 vec2 r=vec2(d,2);
 vec3 m=q-vec3(0,0,-1.1);m.zy=rot(-.06)*m.zy;float an=atan(m.x,m.z),yy=sat(m.y/1.4);
 float c=(length(m.xz*vec2(1.,1.12))-mix(.33,.17,pow(yy,.7))-(1.-yy)*.028*sin(an*9.+m.y*2.)-.01*sin(an*17.))*.75;
 c=max(c,max(m.y-1.42,.05-m.y));
 c=smin(c,length((m-vec3(0,1.36,0))*vec3(.8,1.25,1.))-.2,.12);
 float hd=length((m-vec3(0,1.62,.02))*vec3(1.1,.9,1.))-.145;hd=max(hd,-(length(m-vec3(0,1.6,.17))-.1));
 c=smin(c,hd,.09);
 c=smin(c,cap(m,vec3(.17,1.3,.03),vec3(.42,1.02,.22),.055),.08);
 c=smin(c,cap(m,vec3(-.17,1.3,.03),vec3(.3,1.2,.3),.05),.06);
 if(c<r.x)r=vec2(c,3);
 c=cap(m,vec3(.28,1.95,.36),vec3(.75,-.6,-.25),.022);
 c=min(c,cap(q,vec3(0,.5,2.2),vec3(0,1.45,2.5),.02));c=min(c,cap(q,vec3(0,1.45,2.5),vec3(0,1.42,2.72),.014));
 c=min(c,cap(q,vec3(0,1.33,2.72),vec3(0,1.345,2.72),.075));
 if(c<r.x)r=vec2(c,2);
 c=length((q-vec3(0,1.22,2.72))*vec3(1,.8,1))-.06;if(c<r.x)r=vec2(c,4);
 return r;}

// distance to the nearest of n evenly spread points on a sphere (inverse spherical Fibonacci, Keinert et al.)
float fib(vec3 p,float n){const float G=1.6180339;float f=min(atan(p.y,p.x),PI),c=p.z,k=max(2.,floor(log(n*PI*2.236068*(1.-c*c))/log(G+1.))),F=pow(G,k)/2.236068;
 vec2 g=floor(vec2(F,F*G)+.5),a=2.*g/n,b=2.*PI*(fract((g+1.)*G)-(G-1.));mat2 I=mat2(a.y,-a.x,b.y,-b.x)/(a.y*b.x-a.x*b.y);vec2 q=floor(I*vec2(f,c-1.+1./n));float d=8.;
 for(int s=0;s<4;s++){float i=clamp(dot(g,q+vec2(s&1,s>>1)),0.,n-1.),z=1.-(2.*i+1.)/n;f=2.*PI*fract(i*G);vec3 e=vec3(vec2(cos(f),sin(f))*sqrt(1.-z*z),z)-p;d=min(d,dot(e,e));}
 return sqrt(d);}
float spk(vec3 n,out float base){n.xz=rot(T*.13)*n.xz;n.xy=rot(.4)*n.xy;float d=fib(n,190.);base=smoothstep(.06,.15,d);
 float f=.5+.5*sin(n.x*3.+T*1.1)*sin(n.y*3.4-T*.8)+.35*sin(n.z*5.+T*1.7);d=sat(1.-d/.15);return d*d*(3.-2.*d)*(.35+.65*d)*max(f,.12);}
float orb(vec3 p){vec3 q=p-SPH;float r=length(q);if(r>SPR*1.9+.6)return r-SPR*1.6;
 vec3 n=q/r;float k=sin(n.x*4.+T*.7)*sin(n.y*5.-T*.5)*sin(n.z*4.+T*.6),b;
 return (r-SPR*(1.+.035*k+smoothstep(.12,1.,AWAKE)*(.34+.22*PULSE)*spk(n,b)))*(1.-.45*sat(AWAKE));}
float shards(vec3 p){vec3 q=p-SPH;float bd=max(length(q)-SPR*3.4,SPR*1.5-length(q));if(bd>1.5||AWAKE<.01)return AWAKE<.01?1e3:bd;
 q.xy=rot(.32)*q.xy;q.yz=rot(.2)*q.yz;float a=atan(q.z,q.x)+T*.16,n=19.,i=floor(a/6.2832*n+.5);float h=h1(mod(i,n)*3.3);
 a-=i*6.2832/n;float R=SPR*mix(1.7,2.15+h*.8,AWAKE);float l=length(q.xz);vec3 c=vec3(l*cos(a)-R,q.y-(h-.5)*1.3,l*sin(a));
 c.xy=rot(T*(h-.3)+h*9.)*c.xy;c.yz=rot(T*.4*h+h*5.)*c.yz;
 return box(c,vec3(.2+.35*h1(h*7.),.12+.2*h,.3+.3*h1(h*13.)))*.8-.02;}
float rain(vec3 p){vec2 c=p.xz-SPH.xz;float bd=max(length(c)-6.5,p.y-SPH.y+SPR*.6);if(bd>.8||RISE<.01)return RISE<.01?1e3:bd;
 vec2 i=floor(p.xz/.9);float h=h2(i+3.),s=.35+h*.8;float y=p.y-T*s-h*20.;float j=floor(y/1.7);float k=h2(i+j*17.);
 vec3 q=vec3(p.xz-(i+.5)*.9,y-(j+.5)*1.7).xzy;q.xz-=(vec2(k,fract(k*17.))-.5)*.5;
 float e=1.-smoothstep(3.,6.5,length(i*.9-SPH.xz));float r=(.02+.085*k*k)*RISE*e*step(.35,fract(k*7.3));q.y*=.8;
 return max(min(length(q)-r,.4),bd);}

vec2 map(vec3 p){vec2 r=vec2(min(temple(p),pylons(p)),1);vec2 b=boat(p);if(b.x<r.x)r=b;
 float d=orb(p);if(d<r.x)r=vec2(d,5);d=shards(p);if(d<r.x)r=vec2(d,6);d=rain(p);if(d<r.x)r=vec2(d,7);return r;}
vec3 nor(vec3 p,float e){vec2 h=vec2(e,-e);return normalize(h.xyy*map(p+h.xyy).x+h.yyx*map(p+h.yyx).x+h.yxy*map(p+h.yxy).x+h.xxx*map(p+h.xxx).x+1e-7);}

vec4 smo(vec2 u){u=u*512.+.5;vec2 i=floor(u),f=u-i;f=f*f*f*(f*(f*6.-15.)+10.);return textureLod(TN,(i+f-.5)/512.,0.);}
vec3 skyt(vec3 d,float l){d.y=max(d.y,0.);return textureLod(TS,vec2(atan(d.z,d.x)/(2.*PI),sqrt(d.y)*.985+.008),l).rgb;}
vec3 sky(vec3 d,bool prim){vec3 c=skyt(d,0.);float y=max(d.y,0.);float mu=dot(d,SUN);
 vec3 hz=skyt(normalize(vec3(d.x,.03,d.z)),2.);
 // stars, only once the sky is dark enough
 if(prim&&d.y>.02){vec2 q=d.xz/(1.+d.y)*340.;vec2 i=floor(q);float h=h2(i);vec2 o=vec2(h2(i+9.),h2(i+5.))*.7+.15;
  c+=vec3(.8,.9,1)*.35*pow(sat((h-.985)/.015),3.)*smoothstep(.22,.05,length(fract(q)-o))*smoothstep(.09,.0,dot(c,vec3(.33)))*sat(d.y*4.);}
 // two cloud decks, lit by sampling density toward the light
 vec2 sd=normalize(SUN.xz+1e-4);vec3 lit=skyt(normalize(vec3(SUN.x,.035,SUN.z)),1.)*1.7;
 for(int i=0;i<2;i++){float f=float(i);vec2 q=d.xz/(y+.09-.02*f)*(.055+.05*f)+vec2(.0021,.0013)*T*(1.+f)+f*.37;
  vec2 st=vec2(1.,1.+f*1.1);
  float n=textureLod(TN,q*st,1.).x*.62+textureLod(TN,q*st*3.1+.3,0.).w*.27+textureLod(TN,q*st*9.,0.).x*.11;
  float n2=textureLod(TN,(q+sd*.022)*st,2.).x*.7+textureLod(TN,(q+sd*.022)*st*3.1+.3,1.).w*.3;
  float cv=mix(.60,.44,CLOUD)+.03*f,a=smoothstep(cv,cv+.17,n)*smoothstep(.0,.13,y)*(.9-.35*f);
  float sh=sat(.55+(n-n2)*4.5)*exp(-smoothstep(cv,cv+.35,n)*1.1);
  vec3 cc=skyt(vec3(d.x,.5,d.z),3.)*.75+lit*sh*(.35+1.1*pow(sat(mu*.5+.5),3.))+KC*.012*sh;
  c=mix(c,cc,a*.92);}
 // distant coast, only ever a silhouette in haze
 float az=atan(d.z,d.x)*.159;
 for(int i=0;i<2;i++){float f=float(i);float m=(textureLod(TN,vec2(az*(2.+f)+f*.3,.21+f*.3),0.).x-.42+f*.03)*(.2-.09*f);
  c=mix(c,mix(hz*.62,hz,.62-.42*f),smoothstep(-.0012,.0012,m-d.y)*.9);}
 // sun disc
 float up=smoothstep(-.02,.01,SUN.y);
 if(prim)c+=up*KC*(26.*smoothstep(.99985,.99994,mu)+.10*pow(sat(mu),1400.)+.02*pow(sat(mu),60.));
 return c;}

// light map lookups
void lb(out vec3 r,out vec3 v){r=normalize(cross(KD,vec3(.01,1,.02)));v=cross(r,KD);}
float vis(vec3 p,vec2 j){vec3 r,v;lb(r,v);vec3 q=p-vec3(0,15,58);vec2 u=vec2(dot(q,r),dot(q,v))/82.;if(max(abs(u.x),abs(u.y))>.99)return 1.;
 return 120.-dot(q,KD)<textureLod(TL,u*.5+.5+j,0.).w+.22?1.:0.;}
// one real bounce: the lit texels of the light map become small area lights
vec3 bounce(vec3 p,vec3 n,int N){vec3 r,v,s=vec3(0);lb(r,v);vec3 q=p-vec3(0,15,58);vec2 c=vec2(dot(q,r),dot(q,v));
 for(int i=0;i<N;i++){float R=rnd()*38.+.3,a=rnd()*6.2832;vec2 u=c+R*vec2(cos(a),sin(a));if(max(abs(u.x),abs(u.y))>81.)continue;
  vec4 l=textureLod(TL,u/164.+.5,0.);if(l.w>239.)continue;
  vec3 w=r*u.x+v*u.y+KD*(120.-l.w)-q;float d2=dot(w,w);w/=sqrt(d2);
  float wet=step(.99,l.y)*step(p.y,60.);
  s+=mix(vec3(.42,.38,.34),vec3(.30,.36,.36),wet)*R*max(0.,-dot(l.xyz,w))*max(0.,dot(n,w))/(d2+5.);}
 return s*KC*(2.*PI*38./PI)/float(N);}

float inside(vec3 p){vec3 q=abs(p-vec3(0,9,60))-vec3(16,14,58);return smoothstep(3.,-5.,max(q.x,max(q.y,q.z)));}
float open_(vec3 p){float i=inside(p);return mix(1.,.05+.5*exp(-max(p.z,0.)/16.)+.16*exp(-length(p-vec3(0,9,118))/12.)+.06*sat(p.y/22.),i);}
vec3 amb(vec3 p,vec3 n){return (mix(skyt(normalize(n+vec3(0,.6,0)),4.),skyt(vec3(n.x*.2,1,n.z*.2),3.)*1.6,inside(p)*.8)*.75+skyt(vec3(0,1,0),4.)*.25*(.5+.5*n.y)+KC*.006)*open_(p);}
vec3 emberC(){return mix(vec3(1.,.42,.14),vec3(1.,.63,.32),PULSE);}
float emberI(){return AWAKE*AWAKE*(34.+95.*PULSE)*SPR*SPR*.35;}

float ggx(float nh,float a){a*=a;float d=nh*nh*(a-1.)+1.;return a/(PI*d*d+1e-6);}
vec3 lobe(vec3 n,vec3 v,vec3 l,vec3 al,float ro,float f0){float nl=max(dot(n,l),0.);vec3 h=normalize(v+l);float a=ro*ro,nv=max(dot(n,v),.03),k=(ro+1.)*(ro+1.)/8.;
 float f=f0+(1.-f0)*pow(1.-max(dot(v,h),0.),5.);
 float s=ggx(max(dot(n,h),0.),a)*f/(4.*(nv*(1.-k)+k)*(nl*(1.-k)+k));return nl*(al/PI+s)*PI;}

// board-marked concrete
vec4 conc(vec2 u,float up,out float ro,out float hgt,float lod){
 float a=textureLod(TN,u/31.,lod-5.).x,b=textureLod(TN,u/5.3+.4,lod-2.5).w,c=textureLod(TN,u/1.1,lod).z,f=textureLod(TN,u*1.3,lod+.5).x;
 float bd=u.y/.42,bi=floor(bd),bf=abs(fract(bd)-.5),fade=exp2(-max(lod-1.5,0.));
 float br=h1(bi*1.7+floor(u.x/4.5+h1(bi)*3.)*5.3);
 float seam=smoothstep(.5,.455,bf);
 vec2 pj=abs(fract(u/vec2(4.5,3.36))-.5)*vec2(4.5,3.36);float jo=smoothstep(.0,.03,min(2.25-pj.x,1.68-pj.y)-.012);
 vec2 th=vec2(fract(u.x/2.25)-.5,fract(u.y/1.68)-.5)*vec2(2.25,1.68);float ho=smoothstep(.032,.05,length(th));
 float g=textureLod(TN,vec2(u.x/2.1,u.y/60.),lod-2.).x;
 float drip=smoothstep(.5,.72,g)*smoothstep(.35,.6,a);
 vec3 al=mix(vec3(.30,.285,.27),vec3(.47,.45,.42),sat((a-.3)*1.7+(b-.5)*.9));
 al*=1.+(br-.5)*.24*up*fade;al*=.86+.28*f;al*=1.-.34*drip*up*smoothstep(.42,.62,b);al*=mix(.62,1.,mix(1.,jo*ho,.4+.6*fade));al*=1.-.18*(1.-seam)*up*fade;
 al=mix(al,al*vec3(1.05,.93,.8),smoothstep(.55,.8,b)*.6);
 hgt=(f*.010+c*.006+seam*.006*up+br*.005*up+jo*.02+ho*.03)*fade;
 ro=.78-.3*drip+.1*b;return vec4(al,drip);}

vec3 shade(vec3 p,vec3 n,vec3 v,float mt,float t,int bn){
 vec3 al=vec3(.2),em=vec3(0);float ro=.7,f0=.04;
 if(mt<1.5||mt==6.){vec3 q=p,a=abs(n);if(mt==6.)q=p-SPH;vec2 u=a.y>max(a.x,a.z)?q.xz:a.x>a.z?q.zy:q.xy;float up=a.y>.7?0.:1.;
  float px=t*FOV*2./(RES.y*SCALE)/max(abs(dot(n,v)),.25),lod=log2(max(px*512.*.9,.01)),h0,hx,hy,r2;
  al=conc(u,up,ro,h0,lod).rgb;
  if(bn==0&&t<70.){float e=max(.012,px);conc(u+vec2(e,0),up,r2,hx,lod);conc(u+vec2(0,e),up,r2,hy,lod);
   vec2 g=clamp(vec2(hx-h0,hy-h0)/e,-.9,.9)*.8;n=normalize(n-(a.y>max(a.x,a.z)?vec3(g.x,0,g.y):a.x>a.z?vec3(0,g.y,g.x):vec3(g,0)));}
  float wl=textureLod(TN,p.xz*.05+p.y*.02,0.).x+textureLod(TN,(p.xz+p.y)*.31,0.).w*.5;
  float w=1.-smoothstep(.1,1.5+SEA*1.6*calm(p.xz),p.y-wl*1.2);
  if(mt<1.5){al=mix(al,al*vec3(.22,.25,.2),w);ro=mix(ro,.22,w);
   float w2=1.-smoothstep(1.,4.5+4.*wl,p.y);al*=1.-.35*w2;}
  else {al*=.5;ro=.5;}
 }else if(mt<2.5){vec3 q=toBoat(p);float g=textureLod(TN,vec2(q.z*.2,q.y*2.+q.x*2.),0.).x;al=mix(vec3(.045,.028,.018),vec3(.13,.08,.05),g);ro=.45;al*=.6+.4*smoothstep(.02,.06,abs(fract(q.y*7.)-.5));}
 else if(mt<3.5){vec3 q=toBoat(p);float g=textureLod(TN,q.zy*vec2(3.,2.)+q.x,0.).x;al=vec3(.035,.032,.036)*(.6+g);ro=.85;}
 else if(mt<4.5){return vec3(1.,.55,.2)*LAMP*9.;}
 // sun or moon
 vec3 c=vec3(0);float j1=rnd(),j2=rnd()*6.2832;float nl=dot(n,KD);
 if(nl>0.){float s=vis(p+n*.12,.0018*sqrt(j1)*vec2(cos(j2),sin(j2)));
  if(s>0.&&bn==0){float d=.06;for(int i=0;i<16&&d<9.;i++){vec3 q=p+n*.03+KD*d;float h=min(min(boat(q).x,orb(q)),min(shards(q),pylons(q)));s=min(s,sat(.5+h/(d*.02+.01)));if(s<.02)break;d+=clamp(h,.05,1.5);}}
  c+=KC*s*lobe(n,v,KD,al,ro,f0);}
 // occlusion
 float ao=1.;if(bn==0){float o=0.,w=1.;for(int i=0;i<5;i++){float d=.06+pow(float(i)+rnd()*.7,1.7)*.23;o+=max(0.,d-map(p+n*d).x)*w/d;w*=.8;}ao=pow(sat(1.-o*.3),1.4);}
 else ao=.7;
 float wetc=0.;
 c+=al*amb(p,n)*ao;
 c+=al*bounce(p,n,bn==0?10:3)*mix(1.,ao,.6);
 // light thrown up by the moving water
 if(p.y<14.&&bn==0){vec2 q=p.xz*.21+n.xz*p.y*.12;float w=abs(textureLod(TW,q*.11+T*.006,1.).x+textureLod(TW,q.yx*.13-T*.005,1.).x);wetc=pow(sat(1.-w*3.2),7.)*exp(-p.y*.22);
  c+=al*KC*wetc*.10*inside(p)*sat(.6-n.y);}
 // lantern
 if(LAMP>0.){vec3 l=LP-p;float d2=dot(l,l);l/=sqrt(d2);float s=1.;if(bn==0&&d2<60.){float d=.1,D=sqrt(d2)-.32;for(int i=0;i<10&&d<D;i++){float h=boat(p+n*.04+l*d).x;s=min(s,sat(h*18./d+.2));d+=max(h,.09);}}
  c+=vec3(1.,.52,.2)*LAMP*s*lobe(n,v,l,al,ro,f0)*1.5/(d2+.03);}
 // the sphere
 if(AWAKE>0.){vec3 l=SPH-p;float d2=dot(l,l);l/=sqrt(d2);c+=emberC()*emberI()*lobe(n,v,l,al,ro,f0)*ao/(d2+1.);}
 // cool rim from the sky for wet edges
 float fr=pow(1.-max(dot(n,v),0.),5.);c+=skyt(reflect(-v,n),3.)*open_(p)*fr*(1.-ro)*.6*ao;
 return c;}

// ray march of the solid scene
float trace(vec3 o,vec3 d,float mx,int N,out float m){float t=.02;m=0.;float px=.6*FOV/(RES.y*SCALE);vec2 h;
 for(int i=0;i<N;i++){vec3 p=o+d*t;if(p.y<-1.2&&d.y<0.||p.y>58.&&d.y>0.)return mx;h=map(p);if(h.x<.0008+px*t){m=h.y;return t;}t+=h.x;if(t>mx)return mx;}
 return h.x>.02+px*t*4.?mx:(m=h.y,t);} // ran out of steps: grazing hit, or nothing there
float hsea(vec3 o,vec3 d,float mx){float H=SEA*1.1+.05;if(d.y>-1e-4)return mx;float t=max(0.,(H-o.y)/d.y),e=-(H+o.y)/d.y;
 for(int i=0;i<34;i++){vec3 p=o+d*t;float h=p.y-sea(p.xz,log2(1.+t*.018));if(h<.002+t*.0004)break;t+=h*.92/(.33*SEA*calm(p.xz)+.03-d.y);if(t>mx)return mx;}
 return t;}

float phase(float mu,float g){return (1.-g*g)/(4.*PI*pow(1.+g*g-2.*g*mu,1.5));}
// single scattering through the fog
vec3 air(vec3 o,vec3 d,float t,int N,out float tr){vec3 s=vec3(0);tr=1.;float L=min(t,190.),mu=dot(d,KD),ph=phase(mu,.62)*.75+phase(mu,-.1)*.25,j=rnd(),pt=0.;
 vec3 hz=skyt(normalize(vec3(d.x,.05,d.z)),3.),zn=skyt(vec3(0,1,0),4.)*1.3;
 for(int i=0;i<N;i++){float a=(float(i)+1.)/float(N),t1=a*sqrt(a)*L,dt=t1-pt,x=pt+dt*j;pt=t1;vec3 p=o+d*x;
  float in_=inside(p);float n=textureLod(TN,p.xz*.011+vec2(p.y*.013+T*.0021,T*.0012),0.).x+.5*textureLod(TN,p.xz*.043+vec2(-T*.004,p.y*.05),0.).w;
  float D=FOG*(exp(-max(p.y,0.)*.055)*(.35+1.5*smoothstep(.45,1.05,n))+.10);D*=1.+.8*in_;
  float e=exp(-D*dt);vec3 l=KC*vis(p,vec2(0))*ph*mix(1.15,2.6,in_)+mix(hz,zn,in_*.85)*open_(p)*.95;
  vec3 q=LP-p;l+=vec3(1.,.5,.2)*LAMP*.13/(dot(q,q)+.06);
  q=SPH-p;l+=emberC()*emberI()*.085/(dot(q,q)+2.);
  s+=tr*l*(1.-e);tr*=e;}
 if(t>190.){float D=FOG*.55,y=max(o.y+d.y*190.,0.),b=.055*max(d.y,.004);float q=D*exp(-y*.055)*(1.-exp(-b*(t-190.)))/b,e=exp(-q);s+=tr*(hz+KC*ph*.35*sat(KD.y*30.))*(1.-e);tr*=e;}
 return s;}

void main(){vec2 px=gl_FragCoord.xy;SD=uint(px.x)*1973u+uint(px.y)*9277u+uint(FRAME)*26699u;rnd();rnd();
 vec2 u=((px+JIT)/(RES*SCALE)*2.-1.)*vec2(RES.x/RES.y,1);
 vec3 o=CP,d=normalize(CF+(CR*u.x+CU*u.y)*FOV);
 // boat rides the waves
 vec2 b=U[12].xy;float hd=U[12].z;bC=cos(hd);bS=sin(hd);vec4 w=textureLod(TW,b/64.,4.5);float ca=calm(b);
 bP=vec3(b.x,SEA*ca*(.9*w.x)-.02+.03*sin(T*1.1),b.y);bN=vec3(-w.y,0,-w.z)*SEA*ca*.8;bN.x+=.02*sin(T*.9);
 {vec3 l=vec3(0,1.22,2.72);l.xz=mat2(bC,-bS,bS,bC)*l.xz;LP=bP+l;LP.y+=dot(l.xz,-bN.xz)*.8;}
 vec3 c=vec3(0),th=vec3(1);float dep=3000.;
 for(int k=0;k<3;k++){
  float mt,mx=3000.,t=trace(o,d,k==0?700.:260.,k==0?140:72,mt);if(mt==0.)t=mx;
  float ts=hsea(o,d,k==0?3000.:400.);bool wa=ts<t&&ts<(k==0?2999.:399.);if(wa){t=ts;mt=8.;}
  if(k==0)dep=t;
  float tr;vec3 a=air(o,d,t,k==0?22:7,tr);c+=th*a;th*=tr;
  if(mt==0.){c+=th*sky(d,k==0||mt==0.&&th.x>.5);break;}
  vec3 p=o+d*t;
  if(wa){float lo=log2(1.+t*.018),am=mix(.04,1.,calm(p.xz))*SEA;vec2 q=mat2(.6,-.8,.8,.6)*p.xz;
   float gl=log2(max(t*FOV*2./(RES.y*SCALE)/(64./512.),.001))+.7;
   vec4 A=textureLod(TW,p.xz/64.,gl),B=textureLod(TW,(q*2.7+9.)/64.,gl+1.4),C=textureLod(TW,p.zx/9.+T*.01,gl+2.8);
   vec2 sl=am*(A.yz+1.2*(B.yz*mat2(.6,-.8,.8,.6)))+C.yz*(.035+.12*am);
   float va=am*am*(max(A.w-dot(A.yz,A.yz),0.)+1.44*max(B.w-dot(B.yz,B.yz),0.))+.0004*max(C.w,0.);
   // rings around the boat and below the sphere
   {vec2 r=p.xz-bP.xz;float l=length(r);sl+=r/l*.05*cos(l*5.-T*4.)*exp(-l*.45)*smoothstep(.6,1.6,l);
    r=p.xz-SPH.xz;l=length(r)+.01;sl+=r/l*AWAKE*(.05+.22*PULSE)*cos(l*2.6-T*7.)*exp(-l*.09)*smoothstep(170.,60.,abs(p.z-20.));}
   float z1=rnd(),z2=rnd()*6.2832;sl+=sqrt(-log(max(z1,1e-4))*va*.5)*vec2(cos(z2),sin(z2))*.8;
   vec3 n=normalize(vec3(-sl.x,1,-sl.y));float nv=max(dot(n,-d),.0);if(dot(n,-d)<.02)n=normalize(n-d*(.03-dot(n,-d)));
   float F=.02+.98*pow(1.-max(dot(n,-d),0.),5.);F*=1.-sat(va*1.2)*.4;
   float s=vis(p+vec3(0,.05,0),.0012*vec2(cos(z2),sin(z2)));
   // body colour: scattering in the first metres of water
   float cr=sat(sea(p.xz,lo)/(SEA*1.2+.05)*.5+.5);
   vec3 bc=vec3(.012,.045,.052)*(amb(p,vec3(0,1,0))*1.3+KC*s*max(KD.y,.03)*.8+KC*s*calm(p.xz)*pow(sat(dot(d,KD)),4.)*cr*cr*.5);
   {vec3 l=LP-p;bc+=vec3(1.,.5,.2)*vec3(.03,.05,.03)*LAMP/(dot(l,l)+.5);l=SPH-p;bc+=emberC()*emberI()*vec3(.05,.045,.03)/(dot(l,l)+1.);}
   c+=th*(1.-F)*bc;
   vec3 h=normalize(KD-d);float al=.012+va*1.3;float D=ggx(max(dot(n,h),0.),sqrt(al));
   c+=th*KC*s*min(D*(.02+.98*pow(1.-max(dot(h,KD),0.),5.))*.25/max(max(dot(n,KD),nv),.08),60.)*max(dot(n,KD),0.);
   // foam where the swell breaks on the masonry, and on steep crests
   float df=min(temple(vec3(p.x,.4,p.z)),pylons(vec3(p.x,.4,p.z)));
   float fo=textureLod(TN,p.xz*.09+T*.004,gl-3.).z*textureLod(TN,p.xz*.37-T*.006,gl-1.).x;
   float f=smoothstep(1.7,.0,df+fo*2.6)*smoothstep(.05,.8,am)+smoothstep(.95,1.5,cr*1.5)*smoothstep(.34,.1,fo)*.35*smoothstep(.6,1.,SEA);
   c+=th*f*.55*(amb(p,vec3(0,1,0))+KC*s*max(KD.y,.05));
   th*=F*(1.-f*.7);o=p+vec3(0,.02,0);d=reflect(d,n);d.y=abs(d.y)+.002;d=normalize(d);
  }else{vec3 n=nor(p,max(.0015,t*.0006));
   if(mt==5.||mt==7.){float nv=max(dot(n,-d),0.);vec3 F=mt==5.?vec3(.50,.47,.45)+vec3(.5)*pow(1.-nv,5.):vec3(.03+.97*pow(1.-nv,4.));
    if(mt==5.){float g;vec3 q=normalize(p-SPH);spk(q,g);g*=smoothstep(.5,1.,AWAKE);
      vec2 cu=q.xy*.21+q.z*vec2(.16,.13)+T*.004;float cr=abs(smo(cu+.02*smo(cu*2.7).xw).x-.5)+.3*abs(smo(q.zy*.45+q.x*.2-T*.006).w-.5);
      float hot=g*g*1.1+(1.-g)*smoothstep(.035,.004,cr)*AWAKE*2.4;c+=th*mix(emberC(),vec3(1,.75,.5),sat(hot-.6))*hot*(9.+26.*PULSE);
      F*=1.-.75*sat(hot);
    }else c+=th*(skyt(d,2.)*.4*open_(p)+emberC()*AWAKE*.4)*(1.-F);
    th*=F;o=p+n*.03;d=reflect(d,n);}
   else{c+=th*shade(p,n,-d,mt,t,k);break;}}
  if(max(th.x,max(th.y,th.z))<.004)break;}
 if(!(c.x+c.y+c.z<1e6))c=vec3(0);
 O=vec4(min(c*EXPO,vec3(90)),dep);}
#endif

#if P==5
vec3 tm(vec3 c){return c/(1.+max(c.r,max(c.g,c.b)));}
vec3 it(vec3 c){return c/max(1.-max(c.r,max(c.g,c.b)),.002);}
void main(){vec2 u=gl_FragCoord.xy/RES,z=1./vec2(textureSize(TA,0));vec2 m=(RES*SCALE-.5)*z;
 vec2 s=(gl_FragCoord.xy*SCALE-JIT)*z;vec3 a=vec3(0),b=a;float dn=1e9;vec4 q0=textureLod(TA,min(s,m),0.);vec3 cur=vec3(0);float ws=0.;
 vec2 cp=s/z,ci=floor(cp)+.5;
 for(int y=-1;y<2;y++)for(int x=-1;x<2;x++){vec2 f=ci+vec2(x,y);vec4 q=textureLod(TA,clamp(f*z,z*.5,m),0.);vec3 c=tm(q.rgb);a+=c;b+=c*c;dn=min(dn,q.w);
  vec2 e=f-cp;float w=exp(-2.2*dot(e,e));cur+=c*w;ws+=w;}
 cur/=ws;a/=9.;b=sqrt(max(b/9.-a*a,0.));
 vec2 v=(u*2.-1.)*vec2(RES.x/RES.y,1);vec3 d=CF+(CR*v.x+CU*v.y)*FOV;vec3 p=CP+normalize(d)*dn-U[6].xyz;
 float w=dot(p,U[9].xyz);vec2 h=vec2(dot(p,U[7].xyz)/(RES.x/RES.y),dot(p,U[8].xyz))/(w*U[6].w)*.5+.5;
 float k=max(U[15].z,.07);if(w<0.||h!=clamp(h,0.,1.))k=1.;
 vec3 H=tm(max(textureLod(TB,h,0.).rgb,0.));
 vec3 e=b*1.6+.004;H=clamp(H,a-e,a+e);
 O=vec4(it(mix(H,cur,k)),q0.w);}
#endif

#if P==6
vec3 agx(vec3 v){v=mat3(.8424790,.0423282,.0423756,.0784336,.8784686,.0784336,.0792237,.0791661,.8791430)*v;
 v=(clamp(log2(max(v,1e-9)),-12.47393,4.026069)+12.47393)/16.5;vec3 a=v*v,b=a*a;
 v=15.5*b*a-40.14*b*v+31.96*b-6.868*a*v+.4298*a+.1191*v-.00232;
 v=pow(max(v,0.),vec3(1.36));float l=dot(v,vec3(.2126,.7152,.0722));v=l+(v-l)*1.38;
 return mat3(1.1968790,-.0528968,-.0529716,-.0980209,1.1519031,-.0980434,-.0990297,-.0989612,1.1510737)*v;}
vec3 smp(vec2 u,float l){vec2 s=exp2(l)/RES*.75;return .25*(textureLod(TA,u+s,l).rgb+textureLod(TA,u-s,l).rgb+textureLod(TA,u+s*vec2(1,-1),l).rgb+textureLod(TA,u-s*vec2(1,-1),l).rgb);}
void main(){vec2 fc=gl_FragCoord.xy-U[18].xy,u=fc/RES;if(u!=clamp(u,0.,1.)){O=vec4(0,0,0,1);return;}
 float as=RES.x/RES.y;vec2 q=u-.5;float r2=dot(q*vec2(as,1),q*vec2(as,1));u=.5+q*(1.-.025*(r2-.6));
 float nz=fract(52.9829189*fract(dot(gl_FragCoord.xy+mod(FRAME,64.)*5.588238,vec2(.06711056,.00583715))));
 float z=textureLod(TA,u,0.).w;
 // camera motion for a 180 degree shutter
 vec2 v=(u*2.-1.)*vec2(as,1);vec3 p=CP+normalize(CF+(CR*v.x+CU*v.y)*FOV)*z-U[6].xyz;float w=dot(p,U[9].xyz);
 vec2 mv=(vec2(dot(p,U[7].xyz)/as,dot(p,U[8].xyz))/(w*U[6].w)*.5+.5-u)*U[15].w;if(U[15].z>.5)mv=vec2(0);mv=clamp(mv,-.03,.03);
 float coc=clamp(APER*abs(1./z-1./FOCUS),0.,.016);
 vec3 c=vec3(0);float ws=0.;
 for(int i=0;i<36;i++){float f=float(i)+nz,a=f*2.39996,r=sqrt(f/36.);vec2 o=vec2(cos(a)/as,sin(a))*r;
  float zz=textureLod(TA,u+o*coc,0.).w,cz=clamp(APER*abs(1./zz-1./FOCUS),0.,.016);
  // lens: background never bleeds over something sharp in front of it
  float R=zz>z?min(coc,cz+.0004):max(coc,cz);vec2 k=u+o*R+mv*(fract(f*.618)-.5);
  vec2 ca=q*r2*.0016;vec3 s=vec3(textureLod(TA,k+ca,0.).r,textureLod(TA,k,0.).g,textureLod(TA,k-ca,0.).b);
  float g=1./(1.+.12*max(s.r,max(s.g,s.b)));c+=s*g;ws+=g;}
 c/=ws;
 // glare: wide gaussian pyramid plus a short anamorphic streak
 vec3 b=vec3(0);float wt=.34;for(float l=2.;l<8.;l++){b+=smp(u,l)*wt;wt*=.72;}
 c=mix(c,b*.62,.11)*U[19].rgb;
 vec3 st=vec3(0);for(int i=-9;i<10;i++){float f=float(i);vec3 s=smp(u+vec2(sign(f)*f*f*.0055,0),4.);st+=max(s-2.2,0.)*exp(-abs(f)*.34);}
 c+=min(st*.008,2.)*vec3(.55,.8,1.2);
 c*=mix(1.,.30,smoothstep(.12,1.55,r2));
 c=agx(c);
 float l=dot(c,vec3(.3,.6,.1));c=mix(c,c*vec3(.94,1.0,1.07),(1.-l)*.5);
 c+=(h2(gl_FragCoord.xy+mod(FRAME,97.)*13.7)-.5)*.03*(1.-l*.6);
 // titles
 vec2 k=(u-vec2(.5,.5))*vec2(as,1)/2.39;
 if(U[13].y>0.){vec2 e=k*vec2(1.,2.*1.)*mix(1.12,1.04,U[13].y)*2.1+vec2(.5,.75);if(e==clamp(e,vec2(0,.5),vec2(1)))c=mix(c,vec3(.93,.95,.96),textureLod(TT,vec2(e.x,1.-e.y),0.).r*sat(U[13].y));}
 if(U[13].z>0.){vec2 e=k*vec2(1.,2.)*2.1+vec2(.5,-.20);if(e==clamp(e,vec2(0),vec2(1,.5)))c=mix(c,vec3(.10,.05,.035),textureLod(TT,vec2(e.x,1.-e.y),0.).r*sat(U[13].z)*.92);}
 O=vec4(mix(U[18].z>0.?vec3(1):vec3(0),c,U[13].x),1);}
#endif
