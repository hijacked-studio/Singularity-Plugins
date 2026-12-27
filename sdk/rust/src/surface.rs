//! Tier-2 `SPSF` v1 pixel surface frame builder (board `1024` / HUD hero Retina `2048`)
//! and Tier-3 WGSL shader spec serializer.

use crate::json::json_escape_into;

pub const PIXEL_SURFACE_MAGIC: u32 = 0x5350_5346;
pub const PIXEL_SURFACE_VERSION: u16 = 1;
pub const MAX_PIXEL_SURFACE_DIM: u32 = 1024;
pub const MAX_HUD_HERO_PIXEL_SURFACE_DIM: u32 = 2048;

/// Convenience alias for `singularity:plugin@2.0.0` userland HUD surface authoring.
pub type SpsfWriter = PixelSurfaceFrame;

fn checked_rgba_len(width: u32, height: u32) -> usize {
    usize::try_from(width)
        .ok()
        .and_then(|w| usize::try_from(height).ok().and_then(|h| w.checked_mul(h)))
        .and_then(|px| px.checked_mul(4))
        .unwrap_or(0)
}

/// RGBA8 pixel buffer helper producing compact little-endian `SPSF` v1 frames.
pub struct PixelSurfaceFrame {
    pub width: u32,
    pub height: u32,
    pub dirty_x: u32,
    pub dirty_y: u32,
    pub dirty_width: u32,
    pub dirty_height: u32,
    pub full_clear: bool,
    pub rgba: Vec<u8>,
}

impl PixelSurfaceFrame {
    #[must_use]
    pub fn full(width: u32, height: u32, full_clear: bool) -> Self {
        Self::full_capped(width, height, MAX_PIXEL_SURFACE_DIM, full_clear)
    }

    /// Creates a full HUD hero surface frame clamped to `2048x2048` Retina ceiling.
    #[must_use]
    pub fn hud_full(width: u32, height: u32, full_clear: bool) -> Self {
        Self::full_capped(width, height, MAX_HUD_HERO_PIXEL_SURFACE_DIM, full_clear)
    }

    #[must_use]
    pub fn sub_rect(
        surface_w: u32,
        surface_h: u32,
        dirty_x: u32,
        dirty_y: u32,
        dirty_w: u32,
        dirty_h: u32,
    ) -> Self {
        Self::sub_rect_capped(
            [surface_w, surface_h],
            [dirty_x, dirty_y, dirty_w, dirty_h],
            MAX_PIXEL_SURFACE_DIM,
        )
    }

    /// Creates a dirty sub-rect HUD hero surface frame clamped to `2048x2048`.
    #[must_use]
    pub fn hud_sub_rect(surface: [u32; 2], dirty: [u32; 4]) -> Self {
        Self::sub_rect_capped(surface, dirty, MAX_HUD_HERO_PIXEL_SURFACE_DIM)
    }

    fn full_capped(width: u32, height: u32, cap: u32, full_clear: bool) -> Self {
        let w = width.min(cap);
        let h = height.min(cap);
        Self {
            width: w,
            height: h,
            dirty_x: 0,
            dirty_y: 0,
            dirty_width: w,
            dirty_height: h,
            full_clear,
            rgba: vec![0u8; checked_rgba_len(w, h)],
        }
    }

    fn sub_rect_capped(surface: [u32; 2], dirty: [u32; 4], cap: u32) -> Self {
        let sw = surface[0].min(cap);
        let sh = surface[1].min(cap);
        let dx = dirty[0].min(sw);
        let dy = dirty[1].min(sh);
        let dw = dirty[2].min(sw.saturating_sub(dx));
        let dh = dirty[3].min(sh.saturating_sub(dy));
        Self {
            width: sw,
            height: sh,
            dirty_x: dx,
            dirty_y: dy,
            dirty_width: dw,
            dirty_height: dh,
            full_clear: false,
            rgba: vec![0u8; checked_rgba_len(dw, dh)],
        }
    }

    pub fn set_pixel(&mut self, x: u32, y: u32, rgba: [u8; 4]) {
        if x >= self.dirty_width || y >= self.dirty_height {
            return;
        }
        let Some(off) = usize::try_from(y)
            .ok()
            .and_then(|yy| {
                usize::try_from(self.dirty_width)
                    .ok()
                    .and_then(|dw| yy.checked_mul(dw))
            })
            .and_then(|row| usize::try_from(x).ok().and_then(|xx| row.checked_add(xx)))
            .and_then(|px| px.checked_mul(4))
        else {
            return;
        };
        if let Some(end) = off.checked_add(4)
            && let Some(dst) = self.rgba.get_mut(off..end)
        {
            dst.copy_from_slice(&rgba);
        }
    }

    /// Fills `[x, y, w, h]` inside the dirty rectangle with `rgba`.
    pub fn fill_rect(&mut self, rect: [u32; 4], rgba: [u8; 4]) {
        let x0 = rect[0].min(self.dirty_width);
        let y0 = rect[1].min(self.dirty_height);
        let x1 = rect[0].saturating_add(rect[2]).min(self.dirty_width);
        let y1 = rect[1].saturating_add(rect[3]).min(self.dirty_height);
        for y in y0..y1 {
            for x in x0..x1 {
                self.set_pixel(x, y, rgba);
            }
        }
    }

    /// Copies premultiplied RGBA8 bytes directly into the dirty buffer (clipped to shorter len).
    pub fn blit_rgba(&mut self, src: &[u8]) {
        let n = self.rgba.len().min(src.len());
        if let (Some(dst), Some(from)) = (self.rgba.get_mut(..n), src.get(..n)) {
            dst.copy_from_slice(from);
        }
    }

    #[must_use]
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(32 + self.rgba.len());
        let flags: u16 = if self.full_clear { 1 } else { 0 };
        out.extend_from_slice(&PIXEL_SURFACE_MAGIC.to_le_bytes());
        out.extend_from_slice(&PIXEL_SURFACE_VERSION.to_le_bytes());
        out.extend_from_slice(&flags.to_le_bytes());
        out.extend_from_slice(&self.width.to_le_bytes());
        out.extend_from_slice(&self.height.to_le_bytes());
        out.extend_from_slice(&self.dirty_x.to_le_bytes());
        out.extend_from_slice(&self.dirty_y.to_le_bytes());
        out.extend_from_slice(&self.dirty_width.to_le_bytes());
        out.extend_from_slice(&self.dirty_height.to_le_bytes());
        out.extend_from_slice(&self.rgba);
        out
    }
}

/// Declarative Tier-3 WGSL fragment specification returned by `on_shader_spec`.
pub struct ShaderSpec<'a> {
    pub wgsl_source: &'a str,
    pub target_fps: u32,
    pub params: [f32; 8],
    pub cache_key: u64,
}

impl ShaderSpec<'_> {
    #[must_use]
    pub fn to_json(&self) -> Vec<u8> {
        let mut out = String::with_capacity(self.wgsl_source.len() + 160);
        out.push_str(r#"{"wgsl_source":""#);
        json_escape_into(self.wgsl_source, &mut out);
        out.push_str(r#"","target_fps":"#);
        out.push_str(&self.target_fps.to_string());
        out.push_str(r#","params":["#);
        for (i, p) in self.params.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            if p.is_finite() {
                out.push_str(&p.to_string());
            } else {
                out.push('0');
            }
        }
        out.push_str(r#"],"cache_key":"#);
        out.push_str(&self.cache_key.to_string());
        out.push('}');
        out.into_bytes()
    }
}
