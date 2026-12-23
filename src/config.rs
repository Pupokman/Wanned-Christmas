// Plain, bounded settings. No machine-specific settings in the executable directory.
macro_rules! settings {
 ($($n:ident:$start:expr,$min:expr,$max:expr;)*)=>{
 #[derive(Clone,Debug,PartialEq)] pub struct Cfg{$(pub $n:i32,)*}
 impl Default for Cfg{fn default()->Self{Self{$($n:$start,)*}}}
 impl Cfg{
 pub fn parse(s:&str)->Self{let mut c=Self::default();
 // Older profiles stored a single preset. Explicit new fields take precedence.
 if let Some(kind)=s.lines().filter_map(|l|l.split_once('=')).find(|(k,_)|k.trim()=="kind").map(|(_,v)|v.trim()){
     match kind { "0"=>c.shapes=0x3001, "1"=>c.solo=1,"2"=>c.solo=13,"3"=>c.solo=14, _=>{} }
 }
 for line in s.lines(){if let Some((name,num))=line.split_once('='){
 if let Ok(v)=num.trim().parse::<i32>(){match name.trim(){"edges"=>c.sides=[1,3,15,12][v.clamp(0,3) as usize],$(stringify!($n)=>c.$n=v.clamp($min,$max),)* _=>{}}}
 }} c}
 pub fn encode(&self)->String{let mut s=String::from("[WannedChristmas]\r\n");$(s.push_str(&format!("{}={}\r\n",stringify!($n),self.$n));)*s}
 }}}
settings! {
 tree:1,0,1; model:12,0,15; shuffle:0,0,1; height:300,64,1600; x:-1,-1,65535; y:-1,-1,65535; locked:0,0,1; desktop:0,0,1;
 branches:2,0,6; branch_color:1,0,6; branch_level:2,0,3; branch_speed:1,0,2;
 star:3,0,6; star_color:1,0,6; star_level:2,0,3; star_speed:0,0,2;
 lights:1,0,1; density:100,25,250; sides:1,1,15; garland:0,0,5; bulb_size:1,0,2; pattern:2,0,6; color:0,0,6; level:2,0,3; rate:1,0,2;
 top_inset:0,0,100; top_len:100,1,100; top_pos:50,0,100;
 bottom_inset:0,0,100; bottom_len:100,1,100; bottom_pos:50,0,100;
 left_inset:0,0,100; left_len:100,1,100; left_pos:50,0,100;
 right_inset:0,0,100; right_len:100,1,100; right_pos:50,0,100;
 wire:1,0,3; wire_color:0,0,7; wire_width:2,1,6; wire_alpha:95,5,100;
 sag:10,0,150; span:310,80,1600; pendant:10,0,240; fringe:56,4,240; bead:0,0,240; lengths:0,0,2;
 snow:1,0,1; shapes:65535,1,65535; solo:0,0,16; count:48,5,250; speed:1,0,3; wind:2,0,3; size:1,0,2; alpha:180,30,255; fps:15,5,60; drift:0,0,1; frost:0,0,2;
 lang:0,0,2; clock_style:0,0,3; cursor:0,0,3; countdown:0,0,3; corner:0,0,3; monitor:0,0,31; pause_full:0,0,1; pause_saver:1,0,1; refresh:6,2,15; compat:0,0,1; margin:0,0,8000;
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

impl Cfg {
    pub fn side_settings(&self, side: i32) -> (i32, i32, i32) {
        match side {
            0 => (self.top_inset, self.top_len, self.top_pos),
            1 => (self.bottom_inset, self.bottom_len, self.bottom_pos),
            2 => (self.left_inset, self.left_len, self.left_pos),
            _ => (self.right_inset, self.right_len, self.right_pos),
        }
    }
    pub fn set_sides(&mut self, mask: i32) {
        self.sides = mask;
        self.lights = 1
    }
    pub fn toggle_side(&mut self, side: i32) {
        let mask = if self.lights == 0 {
            1 << side
        } else {
            self.sides ^ (1 << side)
        };
        if mask == 0 {
            self.lights = 0
        } else {
            self.set_sides(mask)
        }
    }
    pub fn reset_position(&mut self, _: i32) {
        self.top_inset = 0;
        self.bottom_inset = 0;
        self.left_inset = 0;
        self.right_inset = 0;
        self.top_len = 100;
        self.bottom_len = 100;
        self.left_len = 100;
        self.right_len = 100;
        self.top_pos = 50;
        self.bottom_pos = 50;
        self.left_pos = 50;
        self.right_pos = 50;
    }
    pub fn copy_wire(&mut self, o: &Cfg) {
        macro_rules! copy{($($k:ident),*)=>{$(self.$k=o.$k;)*}}
        copy!(wire, wire_color, wire_alpha, wire_width, sag, span, pendant, fringe, bead, lengths);
    }
    pub fn copy_strands(&mut self, o: &Cfg) {
        self.copy_wire(o);
        macro_rules! copy{($($k:ident),*)=>{$(self.$k=o.$k;)*}}
        copy!(
            sides,
            lights,
            garland,
            bulb_size,
            density,
            color,
            top_inset,
            top_len,
            top_pos,
            bottom_inset,
            bottom_len,
            bottom_pos,
            left_inset,
            left_len,
            left_pos,
            right_inset,
            right_len,
            right_pos
        );
    }
    pub fn same_strands(&self, o: &Cfg) -> bool {
        let mut c = self.clone();
        c.copy_strands(o);
        c == *self
    }
    pub fn drop_length(&self) -> i32 {
        match self.garland {
            2 => self.fringe,
            4 => self.bead,
            _ => self.pendant,
        }
    }
}
