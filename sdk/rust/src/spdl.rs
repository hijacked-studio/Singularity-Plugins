//! Binary `SPDL` v1 DisplayList builder matching `crates/plugin-api/src/display_list/`.

pub use crate::spdl_types::{
    BorderStyle, CardPrim, ColorSpec, CursorKind, DISPLAY_LIST_MAGIC, DISPLAY_LIST_VERSION,
    HIT_REGION_FLAG_DRAG, HIT_REGION_FLAG_WHEEL, ImposterPrim, MaskKind, MediaPrim,
    SURFACE_FLAG_EXPLICIT_RADIUS, ShapePrim, StrokePrim, SurfaceKind, TEXT_FLAG_ITALIC,
    TEXT_FLAG_MONOSPACE, TEXT_FLAG_NO_WRAP, TEXT_FLAG_VALIGN_BOTTOM, TEXT_FLAG_VALIGN_TOP,
    TextAlign, TextPrim, TextVAlign, ThemeToken,
};

pub struct HitRegionPrim<'a> {
    pub region_id: u32,
    pub rect: [f32; 4],
    pub cursor: CursorKind,
    pub hover_alpha: u8,
    pub flags: u16,
    pub tooltip: Option<&'a str>,
}

/// Fluent builder emitting exact little-endian `SPDL` v1 bytes.
pub struct DisplayListBuilder {
    imposter: [u8; 48],
    prims: Vec<u8>,
    hits: Vec<u8>,
    strings: Vec<u8>,
    prim_count: u16,
    hit_count: u16,
}

impl Default for DisplayListBuilder {
    fn default() -> Self {
        Self::new()
    }
}

impl DisplayListBuilder {
    #[must_use]
    pub fn new() -> Self {
        Self {
            imposter: [0u8; 48],
            prims: Vec::with_capacity(512),
            hits: Vec::with_capacity(128),
            strings: Vec::with_capacity(128),
            prim_count: 0,
            hit_count: 0,
        }
    }

    pub fn imposter_prim(&mut self, imp: &ImposterPrim) -> &mut Self {
        let mut buf = Vec::with_capacity(48);
        push_rect(&mut buf, imp.rect);
        buf.extend_from_slice(&imp.corner_radius.to_le_bytes());
        buf.extend_from_slice(&imp.border_width.to_le_bytes());
        buf.push(imp.border_style as u8);
        buf.push(u8::from(imp.has_shadow));
        buf.extend_from_slice(&0u16.to_le_bytes());
        imp.fill.write_to(&mut buf);
        imp.border.write_to(&mut buf);
        buf.extend_from_slice(&imp.lod_min_screen_px.to_le_bytes());
        if buf.len() == 48 {
            self.imposter.copy_from_slice(&buf);
        }
        self
    }

    /// Emits a `0x01 Card` primitive with explicit [`BorderStyle`] and `lod_min_px`.
    pub fn card_prim(&mut self, card: &CardPrim) -> &mut Self {
        self.prim_count = self.prim_count.saturating_add(1);
        self.prims.extend_from_slice(&[0x01, card.lod_min_px, 0, 0]);
        push_rect(&mut self.prims, card.rect);
        self.prims
            .extend_from_slice(&card.corner_radius.to_le_bytes());
        self.prims
            .extend_from_slice(&card.border_width.to_le_bytes());
        self.prims.push(card.border_style as u8);
        self.prims.push(u8::from(card.has_shadow));
        self.prims.extend_from_slice(&0u16.to_le_bytes());
        card.fill.write_to(&mut self.prims);
        card.border.write_to(&mut self.prims);
        self
    }

    /// Emits a `0x02 Shape` primitive.
    pub fn shape(&mut self, shape: &ShapePrim<'_>) -> &mut Self {
        let (has_asset, off, len) = match shape.asset_ref {
            Some(s) if !s.is_empty() => {
                let (o, l) = self.intern(s);
                (1u16, o, l)
            }
            _ => (0u16, 0u32, 0u32),
        };
        self.prim_count = self.prim_count.saturating_add(1);
        self.prims
            .extend_from_slice(&[0x02, shape.lod_min_px, 0, 0]);
        self.prims.extend_from_slice(&shape.shape_id.to_le_bytes());
        self.prims.extend_from_slice(&has_asset.to_le_bytes());
        push_rect(&mut self.prims, shape.rect);
        self.prims.extend_from_slice(&shape.rotation.to_le_bytes());
        self.prims
            .extend_from_slice(&shape.stroke_width.to_le_bytes());
        shape.fill.write_to(&mut self.prims);
        shape.stroke.write_to(&mut self.prims);
        self.prims.extend_from_slice(&off.to_le_bytes());
        self.prims.extend_from_slice(&len.to_le_bytes());
        self
    }

    /// Emits a `0x03 Text` primitive with vertical alignment, italic, and LOD flags.
    pub fn text_prim(&mut self, t: &TextPrim<'_>) -> &mut Self {
        self.text_with_flags(t, 0)
    }

    /// Emits a `0x03 Text` primitive OR-ing extra flags (`TEXT_FLAG_MONOSPACE` / `NO_WRAP`).
    pub fn text_with_flags(&mut self, t: &TextPrim<'_>, extra_flags: u16) -> &mut Self {
        let (off, len) = self.intern(t.value);
        let flags = t.valign.to_flags() | if t.italic { TEXT_FLAG_ITALIC } else { 0 } | extra_flags;
        let fb = flags.to_le_bytes();
        self.prim_count = self.prim_count.saturating_add(1);
        self.prims
            .extend_from_slice(&[0x03, t.lod_min_px, fb[0], fb[1]]);
        push_rect(&mut self.prims, t.rect);
        self.prims.extend_from_slice(&t.font_size.to_le_bytes());
        self.prims.push(t.align as u8);
        self.prims.push(0);
        self.prims.extend_from_slice(&t.weight.to_le_bytes());
        t.color.write_to(&mut self.prims);
        self.prims.extend_from_slice(&off.to_le_bytes());
        self.prims.extend_from_slice(&len.to_le_bytes());
        self
    }

    /// Emits a `0x04 Media` primitive.
    pub fn media(&mut self, media: &MediaPrim<'_>) -> &mut Self {
        let (off, len) = self.intern(media.asset_ref);
        self.prim_count = self.prim_count.saturating_add(1);
        self.prims
            .extend_from_slice(&[0x04, media.lod_min_px, 0, 0]);
        push_rect(&mut self.prims, media.rect);
        self.prims.extend_from_slice(&off.to_le_bytes());
        self.prims.extend_from_slice(&len.to_le_bytes());
        self.prims
            .extend_from_slice(&media.corner_radius.to_le_bytes());
        self.prims.push(media.mask_kind as u8);
        self.prims.extend_from_slice(&[0, 0, 0]);
        self.prims
            .extend_from_slice(&media.opacity.clamp(0.0, 1.0).to_le_bytes());
        self
    }

    /// Emits a `0x05 Stroke` polyline primitive.
    pub fn stroke(&mut self, stroke: &StrokePrim<'_>) -> &mut Self {
        let count = stroke.points.len().min(1024);
        self.prim_count = self.prim_count.saturating_add(1);
        self.prims
            .extend_from_slice(&[0x05, stroke.lod_min_px, 0, 0]);
        self.prims.extend_from_slice(&(count as u16).to_le_bytes());
        self.prims.extend_from_slice(&0u16.to_le_bytes());
        self.prims.extend_from_slice(&stroke.width.to_le_bytes());
        stroke.color.write_to(&mut self.prims);
        for pt in stroke.points.iter().take(count) {
            self.prims.extend_from_slice(&pt[0].to_le_bytes());
            self.prims.extend_from_slice(&pt[1].to_le_bytes());
        }
        self
    }

    pub fn surface(&mut self, rect: [f32; 4], kind: SurfaceKind, handle: u64) -> &mut Self {
        self.surface_with_lod(rect, kind, handle, 0)
    }

    pub fn surface_with_lod(
        &mut self,
        rect: [f32; 4],
        kind: SurfaceKind,
        handle: u64,
        lod_min_px: u8,
    ) -> &mut Self {
        self.emit_surface(rect, kind, handle, lod_min_px, 0)
    }

    /// Emits a `0x06 Surface` primitive with an explicit corner radius (`0..=255` px).
    pub fn surface_with_radius(
        &mut self,
        rect: [f32; 4],
        kind: SurfaceKind,
        handle: u64,
        radius_px: u8,
        lod_min_px: u8,
    ) -> &mut Self {
        let flags = SURFACE_FLAG_EXPLICIT_RADIUS | u16::from(radius_px);
        self.emit_surface(rect, kind, handle, lod_min_px, flags)
    }

    fn emit_surface(
        &mut self,
        rect: [f32; 4],
        kind: SurfaceKind,
        handle: u64,
        lod_min_px: u8,
        flags: u16,
    ) -> &mut Self {
        let fb = flags.to_le_bytes();
        self.prim_count = self.prim_count.saturating_add(1);
        self.prims
            .extend_from_slice(&[0x06, lod_min_px, fb[0], fb[1]]);
        push_rect(&mut self.prims, rect);
        self.prims.push(kind as u8);
        self.prims.extend_from_slice(&[0, 0, 0]);
        self.prims.extend_from_slice(&handle.to_le_bytes());
        self
    }

    /// Emits a `HitRegion` with optional flags (`HIT_REGION_FLAG_DRAG` / `HIT_REGION_FLAG_WHEEL`).
    pub fn hit_region_prim(&mut self, hit: &HitRegionPrim<'_>) -> &mut Self {
        let (off, len) = match hit.tooltip {
            Some(s) if !s.is_empty() => self.intern(s),
            _ => (0, 0),
        };
        self.hit_count = self.hit_count.saturating_add(1);
        self.hits.extend_from_slice(&hit.region_id.to_le_bytes());
        push_rect(&mut self.hits, hit.rect);
        self.hits.push(hit.cursor as u8);
        self.hits.push(hit.hover_alpha);
        self.hits.extend_from_slice(&hit.flags.to_le_bytes());
        self.hits.extend_from_slice(&off.to_le_bytes());
        self.hits.extend_from_slice(&len.to_le_bytes());
        self
    }

    #[must_use]
    pub fn finish(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(
            16 + 48 + self.prims.len() + self.hits.len() + 4 + self.strings.len(),
        );
        out.extend_from_slice(&DISPLAY_LIST_MAGIC.to_le_bytes());
        out.extend_from_slice(&DISPLAY_LIST_VERSION.to_le_bytes());
        out.extend_from_slice(&self.prim_count.to_le_bytes());
        out.extend_from_slice(&self.hit_count.to_le_bytes());
        out.extend_from_slice(&16u16.to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes());
        out.extend_from_slice(&self.imposter);
        out.extend_from_slice(&self.prims);
        out.extend_from_slice(&self.hits);
        out.extend_from_slice(&(self.strings.len() as u32).to_le_bytes());
        out.extend_from_slice(&self.strings);
        out
    }

    fn intern(&mut self, s: &str) -> (u32, u32) {
        let off = self.strings.len() as u32;
        self.strings.extend_from_slice(s.as_bytes());
        (off, s.len() as u32)
    }
}

fn push_rect(out: &mut Vec<u8>, rect: [f32; 4]) {
    for v in rect {
        out.extend_from_slice(&v.to_le_bytes());
    }
}
