pub(crate) const fn token(id: u16) -> [u8; 8] {
    let b = id.to_le_bytes();
    [1, b[0], b[1], 0, 0, 0, 0, 0]
}

pub(crate) const fn rgba(r: u8, g: u8, b: u8, a: u8) -> [u8; 8] {
    [0, r, g, b, a, 0, 0, 0]
}

pub(crate) struct CardSpec {
    pub(crate) rect: [f32; 4],
    pub(crate) radius: f32,
    pub(crate) border_width: f32,
    pub(crate) fill: [u8; 8],
    pub(crate) border: [u8; 8],
    pub(crate) shadow: bool,
}

pub(crate) struct TextSpec<'a> {
    pub(crate) rect: [f32; 4],
    pub(crate) size: f32,
    pub(crate) align: u8,
    pub(crate) weight: u16,
    pub(crate) color: [u8; 8],
    pub(crate) value: &'a str,
}

pub(crate) struct Spdl {
    w: f32,
    h: f32,
    prims: Vec<u8>,
    hits: Vec<u8>,
    strs: Vec<u8>,
    prim_count: u16,
    hit_count: u16,
}

impl Spdl {
    pub(crate) fn new(w: f32, h: f32) -> Self {
        Self {
            w,
            h,
            prims: Vec::new(),
            hits: Vec::new(),
            strs: Vec::new(),
            prim_count: 0,
            hit_count: 0,
        }
    }

    pub(crate) fn card(&mut self, spec: &CardSpec) {
        self.prim_count += 1;
        self.prims.extend_from_slice(&[0x01, 0, 0, 0]);
        push_rect(&mut self.prims, spec.rect);
        self.prims.extend_from_slice(&spec.radius.to_le_bytes());
        self.prims
            .extend_from_slice(&spec.border_width.to_le_bytes());
        self.prims
            .extend_from_slice(&[0, u8::from(spec.shadow), 0, 0]);
        self.prims.extend_from_slice(&spec.fill);
        self.prims.extend_from_slice(&spec.border);
    }

    pub(crate) fn text(&mut self, spec: &TextSpec<'_>) {
        let off = self.strs.len() as u32;
        self.strs.extend_from_slice(spec.value.as_bytes());
        self.prim_count += 1;
        self.prims.extend_from_slice(&[0x03, 0, 0, 0]);
        push_rect(&mut self.prims, spec.rect);
        self.prims.extend_from_slice(&spec.size.to_le_bytes());
        self.prims.extend_from_slice(&[spec.align, 0]);
        self.prims.extend_from_slice(&spec.weight.to_le_bytes());
        self.prims.extend_from_slice(&spec.color);
        self.prims.extend_from_slice(&off.to_le_bytes());
        self.prims
            .extend_from_slice(&(spec.value.len() as u32).to_le_bytes());
    }

    pub(crate) fn hit(&mut self, id: u32, r: [f32; 4], tip: &str) {
        let off = self.strs.len() as u32;
        self.strs.extend_from_slice(tip.as_bytes());
        self.hit_count += 1;
        self.hits.extend_from_slice(&id.to_le_bytes());
        push_rect(&mut self.hits, r);
        self.hits.extend_from_slice(&[1, 28, 0, 0]);
        self.hits.extend_from_slice(&off.to_le_bytes());
        self.hits
            .extend_from_slice(&(tip.len() as u32).to_le_bytes());
    }

    pub(crate) fn finish(self) -> Vec<u8> {
        let mut out = Vec::with_capacity(64 + self.prims.len() + self.hits.len() + self.strs.len());
        out.extend_from_slice(&0x5350_444Cu32.to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&self.prim_count.to_le_bytes());
        out.extend_from_slice(&self.hit_count.to_le_bytes());
        out.extend_from_slice(&16u16.to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes());
        push_rect(&mut out, [0.0, 0.0, self.w, self.h]);
        out.extend_from_slice(&12.0f32.to_le_bytes());
        out.extend_from_slice(&1.0f32.to_le_bytes());
        out.extend_from_slice(&[0, 1, 0, 0]);
        out.extend_from_slice(&token(1));
        out.extend_from_slice(&token(4));
        out.extend_from_slice(&32.0f32.to_le_bytes());
        out.extend_from_slice(&self.prims);
        out.extend_from_slice(&self.hits);
        out.extend_from_slice(&(self.strs.len() as u32).to_le_bytes());
        out.extend_from_slice(&self.strs);
        out
    }
}

fn push_rect(out: &mut Vec<u8>, rect: [f32; 4]) {
    for v in rect {
        out.extend_from_slice(&v.to_le_bytes());
    }
}
