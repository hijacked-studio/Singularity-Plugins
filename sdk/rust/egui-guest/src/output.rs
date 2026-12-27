//! `TexturesDelta` shadow-buffer coalescing to `SPSF` v1 and `ClippedPrimitive` -> `SHDL` v1.

use std::collections::BTreeMap;

use egui::epaint::{ClippedPrimitive, ImageData, Primitive};
use egui::{Color32, CursorIcon, IMEPurpose, Rect, TextureId, TexturesDelta};
use singularity_plugin_sdk::kernel::{ImePurpose, KernelTextureRef, ShdlVertex, ShdlWriter};
use singularity_plugin_sdk::{CursorKind, PIXEL_SURFACE_MAGIC, PIXEL_SURFACE_VERSION};

const MAX_SHDL_FRAME_VERTICES: usize = 131_072;
const MAX_SHDL_FRAME_INDICES: usize = 262_144;
const MAX_TEXTURE_DIM: usize = 2048;

/// CPU shadow buffer maintaining `egui` textures so multiple deltas coalesce into one `SPSF`.
pub(crate) struct ShadowTexture {
    width: u32,
    height: u32,
    rgba: Vec<u8>,
}

#[inline]
fn unpremultiply_srgba(c: Color32) -> [u8; 4] {
    let [r, g, b, a] = c.to_array();
    if a == 0 || a == 255 {
        return [r, g, b, a];
    }
    // Fast path for egui's white-with-alpha font atlas & anti-aliased disc glyphs:
    // premultiplied `(a, a, a, a)` unpremultiplies exactly to `(255, 255, 255, a)`.
    if r == a && g == a && b == a {
        return [255, 255, 255, a];
    }
    c.to_srgba_unmultiplied()
}

fn write_spsf_header(out: &mut Vec<u8>, full_clear: bool, dims: [u32; 2], dirty: [u32; 4]) {
    let flags: u16 = u16::from(full_clear);
    out.extend_from_slice(&PIXEL_SURFACE_MAGIC.to_le_bytes());
    out.extend_from_slice(&PIXEL_SURFACE_VERSION.to_le_bytes());
    out.extend_from_slice(&flags.to_le_bytes());
    out.extend_from_slice(&dims[0].to_le_bytes());
    out.extend_from_slice(&dims[1].to_le_bytes());
    for v in dirty {
        out.extend_from_slice(&v.to_le_bytes());
    }
}

impl ShadowTexture {
    fn from_image(img: &ImageData) -> Self {
        let ImageData::Color(color) = img;
        let src_w = color.width();
        let w = src_w.min(MAX_TEXTURE_DIM);
        let h = color.height().min(MAX_TEXTURE_DIM);
        let mut rgba = vec![0u8; w.saturating_mul(h).saturating_mul(4)];
        if src_w > 0 && w > 0 && h > 0 {
            let row_bytes = w * 4;
            for (src_row, dst_row) in color
                .pixels()
                .chunks_exact(src_w)
                .take(h)
                .zip(rgba.chunks_exact_mut(row_bytes))
            {
                for (&px, dst) in src_row.iter().take(w).zip(dst_row.as_chunks_mut::<4>().0) {
                    if px == Color32::TRANSPARENT {
                        continue;
                    }
                    *dst = unpremultiply_srgba(px);
                }
            }
        }
        Self {
            width: w as u32,
            height: h as u32,
            rgba,
        }
    }

    fn apply_partial(&mut self, pos: [usize; 2], img: &ImageData) -> [u32; 4] {
        let ImageData::Color(color) = img;
        let px = pos[0] as u32;
        let py = pos[1] as u32;
        let src_w = color.width();
        let pw = (src_w as u32).min(self.width.saturating_sub(px));
        let ph = (color.height() as u32).min(self.height.saturating_sub(py));
        if src_w > 0 && pw > 0 && ph > 0 && self.width > 0 {
            let dst_stride = (self.width as usize) * 4;
            let copy_w = pw as usize;
            let copy_bytes = copy_w * 4;
            let dx = px as usize;
            let dy = py as usize;
            let pixels = color.pixels();
            for ry in 0..ph as usize {
                let src_start = ry * src_w;
                let dst_start = (dy + ry) * dst_stride + dx * 4;
                if let (Some(src_row), Some(dst_row)) = (
                    pixels.get(src_start..src_start + copy_w),
                    self.rgba.get_mut(dst_start..dst_start + copy_bytes),
                ) {
                    for (&c, dst) in src_row.iter().zip(dst_row.as_chunks_mut::<4>().0) {
                        *dst = unpremultiply_srgba(c);
                    }
                }
            }
        }
        [px, py, pw, ph]
    }

    pub(crate) fn encode_full(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(32 + self.rgba.len());
        write_spsf_header(
            &mut out,
            true,
            [self.width, self.height],
            [0, 0, self.width, self.height],
        );
        out.extend_from_slice(&self.rgba);
        out
    }

    fn encode_dirty(&self, rect: [u32; 4]) -> Vec<u8> {
        let [dx, dy, dw, dh] = rect;
        if dx == 0 && dy == 0 && dw == self.width && dh == self.height {
            return self.encode_full();
        }
        let row_len = (dw as usize).saturating_mul(4);
        let payload_len = row_len.saturating_mul(dh as usize);
        let mut out = Vec::with_capacity(32 + payload_len);
        write_spsf_header(&mut out, false, [self.width, self.height], rect);
        let src_stride = (self.width as usize).saturating_mul(4);
        let x_off = (dx as usize).saturating_mul(4);
        for ry in 0..dh as usize {
            let src_start = ((dy as usize) + ry)
                .saturating_mul(src_stride)
                .saturating_add(x_off);
            if let Some(src) = self.rgba.get(src_start..src_start + row_len) {
                out.extend_from_slice(src);
            }
        }
        out
    }
}

/// Applies all texture deltas into `cache` and returns at most one coalesced `SPSF` per surface ID.
pub(crate) fn apply_textures_delta(
    cache: &mut BTreeMap<u32, ShadowTexture>,
    delta: &TexturesDelta,
) -> Vec<(u32, Vec<u8>)> {
    let mut dirty_rects: BTreeMap<u32, [u32; 4]> = BTreeMap::new();
    for (tex_id, image_deltas) in &delta.set {
        let Some(id) = map_texture_id(*tex_id) else {
            continue;
        };
        for image_delta in image_deltas {
            let next_rect = match image_delta.pos {
                None => {
                    let tex = ShadowTexture::from_image(&image_delta.image);
                    let rect = [0, 0, tex.width, tex.height];
                    cache.insert(id, tex);
                    rect
                }
                Some(pos) => {
                    if let Some(tex) = cache.get_mut(&id) {
                        tex.apply_partial(pos, &image_delta.image)
                    } else {
                        let tex = ShadowTexture::from_image(&image_delta.image);
                        let rect = [0, 0, tex.width, tex.height];
                        cache.insert(id, tex);
                        rect
                    }
                }
            };
            if next_rect[2] == 0 || next_rect[3] == 0 {
                continue;
            }
            dirty_rects
                .entry(id)
                .and_modify(|r| *r = union_rect(*r, next_rect))
                .or_insert(next_rect);
        }
    }
    for free_id in &delta.free {
        if let Some(id) = map_texture_id(*free_id) {
            cache.remove(&id);
            dirty_rects.remove(&id);
        }
    }
    let mut out = Vec::with_capacity(dirty_rects.len());
    for (id, rect) in dirty_rects {
        if let Some(tex) = cache.get(&id) {
            out.push((id, tex.encode_dirty(rect)));
        }
    }
    out
}

/// Encodes tessellated `egui` meshes 1:1 into binary `SHDL` v1, clamping `clip_rect` against
/// `screen_rect` so `Rect::EVERYTHING` (`+/-inf`) never leaks non-finite floats into `SHDL`.
pub(crate) fn encode_primitives_shdl(prims: &[ClippedPrimitive], screen_rect: Rect) -> Vec<u8> {
    let mut shdl = ShdlWriter::new();
    let mut total_verts = 0usize;
    let mut total_indices = 0usize;
    for cp in prims {
        let Primitive::Mesh(mesh) = &cp.primitive else {
            continue;
        };
        if mesh.vertices.is_empty() || mesh.indices.is_empty() {
            continue;
        }
        let clipped = cp.clip_rect.intersect(screen_rect);
        if !clipped.is_positive()
            || !clipped.min.x.is_finite()
            || !clipped.min.y.is_finite()
            || !clipped.max.x.is_finite()
            || !clipped.max.y.is_finite()
        {
            continue;
        }
        let next_v = total_verts.saturating_add(mesh.vertices.len());
        let next_i = total_indices.saturating_add(mesh.indices.len());
        if next_v > MAX_SHDL_FRAME_VERTICES || next_i > MAX_SHDL_FRAME_INDICES {
            break;
        }
        total_verts = next_v;
        total_indices = next_i;
        let verts: Vec<ShdlVertex> = mesh
            .vertices
            .iter()
            .map(|v| ShdlVertex {
                pos: [v.pos.x, v.pos.y],
                uv: [v.uv.x, v.uv.y],
                rgba: v.color.to_array(),
            })
            .collect();
        let tex_ref = match map_texture_id(mesh.texture_id) {
            Some(id) => KernelTextureRef::DynamicSurface(id),
            None => KernelTextureRef::White,
        };
        shdl.clipped_mesh(
            [
                clipped.min.x,
                clipped.min.y,
                clipped.width(),
                clipped.height(),
            ],
            tex_ref,
            &verts,
            &mesh.indices,
        );
    }
    shdl.finish()
}

pub(crate) fn map_cursor(icon: CursorIcon) -> CursorKind {
    match icon {
        CursorIcon::PointingHand => CursorKind::Pointer,
        CursorIcon::Text | CursorIcon::VerticalText => CursorKind::Text,
        CursorIcon::Grab => CursorKind::Grab,
        CursorIcon::Grabbing => CursorKind::Grabbing,
        CursorIcon::Move | CursorIcon::AllScroll => CursorKind::Move,
        CursorIcon::Crosshair => CursorKind::Crosshair,
        CursorIcon::NotAllowed | CursorIcon::NoDrop => CursorKind::NotAllowed,
        CursorIcon::ResizeHorizontal
        | CursorIcon::ResizeColumn
        | CursorIcon::ResizeEast
        | CursorIcon::ResizeWest => CursorKind::ResizeHorizontal,
        CursorIcon::ResizeVertical
        | CursorIcon::ResizeRow
        | CursorIcon::ResizeNorth
        | CursorIcon::ResizeSouth => CursorKind::ResizeVertical,
        CursorIcon::ResizeNwSe | CursorIcon::ResizeNorthWest | CursorIcon::ResizeSouthEast => {
            CursorKind::ResizeNwSe
        }
        CursorIcon::ResizeNeSw | CursorIcon::ResizeNorthEast | CursorIcon::ResizeSouthWest => {
            CursorKind::ResizeNeSw
        }
        CursorIcon::ZoomIn => CursorKind::ZoomIn,
        CursorIcon::ZoomOut => CursorKind::ZoomOut,
        CursorIcon::None => CursorKind::None,
        _ => CursorKind::Default,
    }
}

pub(crate) const fn map_ime_purpose(purpose: IMEPurpose) -> ImePurpose {
    match purpose {
        IMEPurpose::Normal => ImePurpose::Normal,
        IMEPurpose::Password => ImePurpose::Password,
        IMEPurpose::Terminal => ImePurpose::Code,
    }
}

fn map_texture_id(id: TextureId) -> Option<u32> {
    match id {
        TextureId::Managed(n) => u32::try_from(n).ok(),
        TextureId::User(_) => None,
    }
}

fn union_rect(a: [u32; 4], b: [u32; 4]) -> [u32; 4] {
    let x0 = a[0].min(b[0]);
    let y0 = a[1].min(b[1]);
    let x1 = a[0].saturating_add(a[2]).max(b[0].saturating_add(b[2]));
    let y1 = a[1].saturating_add(a[3]).max(b[1].saturating_add(b[3]));
    [x0, y0, x1.saturating_sub(x0), y1.saturating_sub(y0)]
}
