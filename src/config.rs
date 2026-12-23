// Plain, bounded settings. No machine-specific settings in the executable directory.
macro_rules! settings {
 ($($n:ident:$start:expr,$min:expr,$max:expr;)*)=>{
 #[derive(Clone,Debug,PartialEq)] pub struct Cfg{$(pub $n:i32,)*}
 impl Default for Cfg{fn default()->Self{Self{$($n:$start,)*}}}
 impl Cfg{
 pub fn parse(s:&str)->Self{let mut c=Self::default();
 for line in s.lines(){if let Some((name,num))=line.split_once('='){
 if let Ok(v)=num.trim().parse::<i32>(){match name.trim(){$(stringify!($n)=>c.$n=v.clamp($min,$max),)* _=>{}}}
 }} c}
 pub fn encode(&self)->String{let mut s=String::from("[WannedChristmas]\r\n");$(s.push_str(&format!("{}={}\r\n",stringify!($n),self.$n));)*s}
 }}}
settings! {
 tree:1,0,1; model:12,0,15; shuffle:0,0,1; height:300,64,1600; x:-1,-1,65535; y:-1,-1,65535; locked:0,0,1; desktop:0,0,1;
 branches:2,0,6; branch_color:1,0,6; branch_level:2,0,3; branch_speed:1,0,2;
 star:3,0,6; star_color:1,0,6; star_level:2,0,3; star_speed:0,0,2;
 lights:1,0,1; density:100,25,250; edges:0,0,3; garland:0,0,3; bulb_size:1,0,2; pattern:2,0,6; color:0,0,6; level:2,0,3; rate:1,0,2;
 snow:1,0,1; kind:0,0,3; count:48,5,250; speed:1,0,3; wind:2,0,3; size:1,0,2; alpha:180,30,255; fps:15,5,60; drift:0,0,1; frost:0,0,2;
 cursor:0,0,3; countdown:0,0,3; corner:0,0,3; monitor:0,0,31; pause_full:0,0,1; pause_saver:1,0,1; refresh:6,2,15; compat:0,0,1; margin:0,0,8000;
}
impl Cfg {
    pub fn geometry(&self, w: i32, h: i32) -> (i32, i32, i32, i32) {
        let height = self.height.min(h).min(w * 3 / 2).max(1);
        let width = if self.model == 0 || self.model >= 12 {
            (height * 2 / 3).max(1)
        } else {
            (height / 2).max(1)
        };
        let pos = |x: i32, end: i32| if x < 0 { (end - 14).max(0) } else { x.min(end) };
        (
            pos(self.x, w - width),
            pos(self.y, h - height),
            width,
            height,
        )
    }
    pub fn zoom(&mut self, delta: i32, w: i32, h: i32) {
        let (x, y, a, b) = self.geometry(w, h);
        self.height = (b + delta).clamp(64, 1600.min(h).max(64));
        let (_, _, c, d) = self.geometry(w, h);
        self.x = (x + (a - c) / 2).clamp(0, w - c);
        self.y = (y + b - d).clamp(0, h - d);
    }
    pub fn moving_lights(&self) -> bool {
        (self.tree != 0 && (self.branches > 1 || self.star > 1))
            || (self.lights != 0 && self.pattern > 1)
    }
}
