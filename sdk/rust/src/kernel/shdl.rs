//! Binary `SHDL` v1 (`Singularity HUD DrawList`) and `SHFE` v1 (`Singularity HUD Frame Envelope`)
//! writers matching `singularity:plugin@2.0.0` byte-for-byte.

use super::shdl_enc::{
    encode_opt_paint, encode_opt_stroke, encode_path_cmd, encode_tex, push_f32s, push_str,
};
use super::shdl_types::{
    FillRule, KernelPaint, KernelTextureRef, PathCommand, ShapedTextSpec, ShdlBatchLine,
    ShdlBatchQuad, ShdlVertex, StrokeStyle, UiTextAlign,
};

pub const SHDL_MAGIC: u32 = 0x5348_444C;
pub const SHDL_VERSION: u16 = 1;
pub const SHFE_MAGIC: u32 = 0x5348_4645;
pub const SHFE_VERSION: u16 = 1;

pub const SHDL_TEXT_FLAG_ITALIC: u8 = 1 << 0;
pub const SHDL_TEXT_FLAG_MONOSPACE: u8 = 1 << 1;
pub const SHDL_TEXT_FLAG_UNDERLINE: u8 = 1 << 2;
pub const SHDL_TEXT_FLAG_STRIKETHROUGH: u8 = 1 << 3;

/// Fluent binary `SHDL` v1 drawlist encoder.
#[derive(Debug, Default)]
pub struct ShdlWriter {
    cmds: Vec<u8>,
    count: u32,
}

impl ShdlWriter {
    #[must_use]
    pub fn new() -> Self {
        Self {
            cmds: Vec::with_capacity(256),
            count: 0,
        }
    }
    pub fn push_transform(&mut self, matrix: [f32; 6]) -> &mut Self {
        self.cmds.push(0x06);
        push_f32s(&mut self.cmds, &matrix);
        self.count = self.count.saturating_add(1);
        self
    }
    pub fn pop_transform(&mut self) -> &mut Self {
        self.cmds.push(0x07);
        self.count = self.count.saturating_add(1);
        self
    }
    pub fn push_clip_rect(&mut self, rect: [f32; 4]) -> &mut Self {
        self.cmds.push(0x08);
        push_f32s(&mut self.cmds, &rect);
        self.count = self.count.saturating_add(1);
        self
    }
    pub fn push_clip_rounded(&mut self, rect: [f32; 4], radius: f32) -> &mut Self {
        self.cmds.push(0x09);
        push_f32s(&mut self.cmds, &rect);
        self.cmds.extend_from_slice(&radius.to_le_bytes());
        self.count = self.count.saturating_add(1);
        self
    }
    pub fn pop_clip(&mut self) -> &mut Self {
        self.cmds.push(0x0A);
        self.count = self.count.saturating_add(1);
        self
    }
    pub fn clipped_mesh(
        &mut self,
        clip_rect: [f32; 4],
        texture: KernelTextureRef<'_>,
        vertices: &[ShdlVertex],
        indices: &[u32],
    ) -> &mut Self {
        self.cmds.push(0x01);
        push_f32s(&mut self.cmds, &clip_rect);
        encode_tex(&mut self.cmds, &texture);
        self.cmds
            .extend_from_slice(&(vertices.len() as u32).to_le_bytes());
        self.cmds
            .extend_from_slice(&(indices.len() as u32).to_le_bytes());
        for v in vertices {
            push_f32s(&mut self.cmds, &v.pos);
            push_f32s(&mut self.cmds, &v.uv);
            self.cmds.extend_from_slice(&v.rgba);
        }
        for &i in indices {
            self.cmds.extend_from_slice(&i.to_le_bytes());
        }
        self.count = self.count.saturating_add(1);
        self
    }
    pub fn vector_path(
        &mut self,
        content_hash: u64,
        fill_rule: FillRule,
        fill: Option<&KernelPaint<'_>>,
        stroke: Option<StrokeStyle<'_>>,
        commands: &[PathCommand],
    ) -> &mut Self {
        self.cmds.push(0x02);
        self.cmds.extend_from_slice(&content_hash.to_le_bytes());
        self.cmds.push(match fill_rule {
            FillRule::NonZero => 0,
            FillRule::EvenOdd => 1,
        });
        encode_opt_paint(&mut self.cmds, fill);
        encode_opt_stroke(&mut self.cmds, stroke);
        self.cmds
            .extend_from_slice(&(commands.len().min(u16::MAX as usize) as u16).to_le_bytes());
        for c in commands {
            encode_path_cmd(&mut self.cmds, *c);
        }
        self.count = self.count.saturating_add(1);
        self
    }
    pub fn batch_quads(
        &mut self,
        texture: KernelTextureRef<'_>,
        quads: &[ShdlBatchQuad],
    ) -> &mut Self {
        self.cmds.push(0x03);
        encode_tex(&mut self.cmds, &texture);
        self.cmds
            .extend_from_slice(&(quads.len() as u32).to_le_bytes());
        for q in quads {
            push_f32s(&mut self.cmds, &q.rect);
            push_f32s(&mut self.cmds, &q.uv_rect);
            self.cmds.extend_from_slice(&q.rgba);
            self.cmds.extend_from_slice(&q.radius.to_le_bytes());
        }
        self.count = self.count.saturating_add(1);
        self
    }
    pub fn batch_lines(&mut self, lines: &[ShdlBatchLine]) -> &mut Self {
        self.cmds.push(0x04);
        self.cmds
            .extend_from_slice(&(lines.len() as u32).to_le_bytes());
        for l in lines {
            push_f32s(&mut self.cmds, &l.p0);
            push_f32s(&mut self.cmds, &l.p1);
            self.cmds.extend_from_slice(&l.rgba);
            self.cmds.extend_from_slice(&l.width.to_le_bytes());
        }
        self.count = self.count.saturating_add(1);
        self
    }
    pub fn shaped_text(&mut self, spec: &ShapedTextSpec<'_>) -> &mut Self {
        self.cmds.push(0x05);
        push_f32s(&mut self.cmds, &spec.pos);
        self.cmds.extend_from_slice(&spec.font_size.to_le_bytes());
        self.cmds.extend_from_slice(&spec.weight.to_le_bytes());
        self.cmds.push(spec.flags);
        self.cmds.push(match spec.align {
            UiTextAlign::Left => 0,
            UiTextAlign::Center => 1,
            UiTextAlign::Right => 2,
        });
        self.cmds.extend_from_slice(&spec.color);
        self.cmds
            .extend_from_slice(&spec.max_width.unwrap_or(0.0).to_le_bytes());
        push_str(&mut self.cmds, spec.text);
        push_str(&mut self.cmds, spec.font_asset.unwrap_or(""));
        self.count = self.count.saturating_add(1);
        self
    }
    pub fn fill_rect(&mut self, rect: [f32; 4], rgba: [u8; 4]) -> &mut Self {
        self.batch_quads(
            KernelTextureRef::White,
            &[ShdlBatchQuad {
                rect,
                uv_rect: [0.0, 0.0, 1.0, 1.0],
                rgba,
                radius: 0.0,
            }],
        )
    }
    pub fn rounded_rect(
        &mut self,
        rect: [f32; 4],
        radius: f32,
        fill: Option<&KernelPaint<'_>>,
        stroke: Option<StrokeStyle<'_>>,
    ) -> &mut Self {
        let [x, y, w, h] = rect;
        let rad = radius.clamp(0.0, (w.min(h) * 0.5).max(0.0));
        let mut cmds = Vec::with_capacity(6);
        if rad <= 0.01 {
            cmds.extend_from_slice(&[
                PathCommand::MoveTo([x, y]),
                PathCommand::LineTo([x + w, y]),
                PathCommand::LineTo([x + w, y + h]),
                PathCommand::LineTo([x, y + h]),
                PathCommand::Close,
            ]);
        } else {
            let q = std::f32::consts::FRAC_PI_2;
            cmds.push(PathCommand::MoveTo([x + rad, y]));
            for (cx, cy, a0) in [
                (x + w - rad, y + rad, -q),
                (x + w - rad, y + h - rad, 0.0),
                (x + rad, y + h - rad, q),
                (x + rad, y + rad, std::f32::consts::PI),
            ] {
                cmds.push(PathCommand::ArcTo {
                    center: [cx, cy],
                    radius: rad,
                    start_angle: a0,
                    end_angle: a0 + q,
                });
            }
            cmds.push(PathCommand::Close);
        }
        let mut hash = hash_path_bytes(&[x, y, w, h, rad]);
        let mut paint_buf = Vec::with_capacity(64);
        encode_opt_paint(&mut paint_buf, fill);
        encode_opt_stroke(&mut paint_buf, stroke);
        for b in paint_buf {
            hash ^= u64::from(b);
            hash = hash.wrapping_mul(0x0100_0000_01B3);
        }
        self.vector_path(hash, FillRule::NonZero, fill, stroke, &cmds)
    }
    #[must_use]
    pub fn finish(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(12 + self.cmds.len());
        out.extend_from_slice(&SHDL_MAGIC.to_le_bytes());
        out.extend_from_slice(&SHDL_VERSION.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&self.count.to_le_bytes());
        out.extend_from_slice(&self.cmds);
        out
    }
}

/// Encodes a 1-hop binary `SHFE` v1 envelope packing JSON outcome + `SHDL` + `SPSF` surfaces.
#[must_use]
pub fn encode_shfe(
    json: &[u8],
    shdl_surfaces: &[(u32, &[u8])],
    spsf_surfaces: &[(u32, &[u8])],
) -> Vec<u8> {
    let mut cap = 16 + json.len();
    for &(_, b) in shdl_surfaces.iter().chain(spsf_surfaces.iter()) {
        cap = cap.saturating_add(8 + b.len());
    }
    let mut out = Vec::with_capacity(cap);
    out.extend_from_slice(&SHFE_MAGIC.to_le_bytes());
    out.extend_from_slice(&SHFE_VERSION.to_le_bytes());
    out.extend_from_slice(&(shdl_surfaces.len() as u16).to_le_bytes());
    out.extend_from_slice(&(json.len() as u32).to_le_bytes());
    out.extend_from_slice(&(spsf_surfaces.len() as u16).to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(json);
    for &(id, b) in shdl_surfaces {
        out.extend_from_slice(&id.to_le_bytes());
        out.extend_from_slice(&(b.len() as u32).to_le_bytes());
        out.extend_from_slice(b);
    }
    for &(id, b) in spsf_surfaces {
        out.extend_from_slice(&id.to_le_bytes());
        out.extend_from_slice(&(b.len() as u32).to_le_bytes());
        out.extend_from_slice(b);
    }
    out
}

/// Deterministic 64-bit FNV-1a hash helper for `VectorPath` `content_hash` caching.
#[must_use]
pub fn hash_path_bytes(values: &[f32]) -> u64 {
    let mut h = 0xCBF2_9CE4_8422_2325_u64;
    for &v in values {
        for b in v.to_le_bytes() {
            h ^= u64::from(b);
            h = h.wrapping_mul(0x0100_0000_01B3);
        }
    }
    h
}
