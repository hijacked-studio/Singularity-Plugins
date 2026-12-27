//! Shared unique IDs and pure Apple-proportioned layout geometry for Palette Studio's HUD.

pub(crate) const PANEL_DEFAULT_OUTER_W: f32 = 368.0;
pub(crate) const PANEL_DEFAULT_INNER_W: f32 = 344.0;
pub(crate) const PANEL_DEFAULT_INNER_H: f32 = 424.0;
pub(crate) const LIBRARY_WIDTH: f32 = 220.0;
pub(crate) const HEX_ROW_H: f32 = 34.0;
pub(crate) const HEX_BOX_W: f32 = 92.0;
pub(crate) const HEX_COPY_W: f32 = 44.0;
pub(crate) const POPOVER_W: f32 = 200.0;
pub(crate) const PAD_X: f32 = 14.0;

pub(crate) const LAYER_ROOT: u32 = 1;
pub(crate) const LAYER_MAIN_COL: u32 = 2;
pub(crate) const LAYER_TOP_SURFACE: u32 = 3;
pub(crate) const LAYER_HEX_ROW: u32 = 4;
pub(crate) const LAYER_IDENTITY: u32 = 5;
pub(crate) const LAYER_HEX_BOX: u32 = 6;
pub(crate) const LAYER_HEX_BG: u32 = 7;
pub(crate) const LAYER_HEX_INPUT: u32 = 8;
pub(crate) const LAYER_HEX_COPY: u32 = 9;
pub(crate) const LAYER_BOTTOM_SURFACE: u32 = 10;
pub(crate) const LAYER_LIBRARY_VP: u32 = 20;
pub(crate) const LAYER_LIBRARY_SURFACE: u32 = 21;
pub(crate) const LAYER_FLOATING_MENU: u32 = 50;
pub(crate) const LAYER_POPOVER_SURFACE: u32 = 51;

pub(crate) const SURFACE_TOP: u32 = 1;
pub(crate) const SURFACE_IDENTITY: u32 = 2;
pub(crate) const SURFACE_HEX_BG: u32 = 3;
pub(crate) const SURFACE_HEX_COPY: u32 = 4;
pub(crate) const SURFACE_BOTTOM: u32 = 5;
pub(crate) const SURFACE_LIBRARY: u32 = 6;
pub(crate) const SURFACE_POPOVER: u32 = 7;

pub(crate) const HEADER_LIBRARY_ID: u32 = 901;

pub(crate) const REGION_HARMONY_MENU: u32 = 100;
pub(crate) const REGION_EYEDROP: u32 = 101;
pub(crate) const REGION_ACTIONS_MENU: u32 = 102;
pub(crate) const REGION_SWATCH_BASE: u32 = 110;
pub(crate) const REGION_LOCK_BASE: u32 = 120;

pub(crate) const REGION_WCAG_PILL: u32 = 140;
pub(crate) const REGION_COPY_HEX: u32 = 150;

pub(crate) const REGION_TAB_ADJUST: u32 = 160;
pub(crate) const REGION_TAB_SHADES: u32 = 161;
pub(crate) const REGION_SLIDER_H: u32 = 162;
pub(crate) const REGION_SLIDER_C: u32 = 163;
pub(crate) const REGION_SLIDER_L: u32 = 164;
pub(crate) const REGION_RAMP_BASE: u32 = 170;
pub(crate) const REGION_SHUFFLE: u32 = 180;
pub(crate) const REGION_BOARD_STRIP: u32 = 181;

pub(crate) const REGION_LIB_SAVE: u32 = 200;
pub(crate) const REGION_LIB_LOAD_BASE: u32 = 210;
pub(crate) const REGION_LIB_DEL_BASE: u32 = 300;

pub(crate) const REGION_POP_HARMONY_BASE: u32 = 400;
pub(crate) const REGION_POP_CVD_BASE: u32 = 410;
pub(crate) const REGION_POP_HARMONIZE: u32 = 420;
pub(crate) const REGION_POP_BOARD_STRIP: u32 = 430;
pub(crate) const REGION_POP_BOARD_APPLY: u32 = 431;
pub(crate) const REGION_POP_BOARD_EXTRACT: u32 = 432;
pub(crate) const REGION_POP_EXPORT_HEX: u32 = 440;
pub(crate) const REGION_POP_EXPORT_CSS: u32 = 441;
pub(crate) const REGION_POP_EXPORT_OKLCH: u32 = 442;
pub(crate) const REGION_POP_EXPORT_TW: u32 = 443;
pub(crate) const REGION_POP_SAVE: u32 = 450;

pub(crate) const LIB_HEADER_H: f32 = 34.0;
pub(crate) const LIB_SECTION_H: f32 = 22.0;
pub(crate) const LIB_ROW_H: f32 = 44.0;

/// Splits inner panel height into calm header+ribbon, identity+hex bar, and inspector+actions.
#[must_use]
pub(crate) fn compute_section_heights(total_h: f32) -> (f32, f32) {
    let ribbon_h = (total_h * 0.35).clamp(118.0, 196.0);
    let top_h = 62.0 + ribbon_h;
    let bot_h = (total_h - top_h - HEX_ROW_H).max(176.0);
    (top_h, bot_h)
}

/// Shared geometry for the top header bar and unified 5-color ribbon.
#[derive(Debug, Clone, Copy)]
pub(crate) struct TopLayout {
    pub(crate) harmony_btn: [f32; 4],
    pub(crate) eyedrop_btn: [f32; 4],
    pub(crate) more_btn: [f32; 4],
    pub(crate) ribbon_rect: [f32; 4],
}

impl TopLayout {
    #[must_use]
    pub(crate) fn compute(size: [f32; 2], harmony_label_w: f32) -> Self {
        let w = size[0].max(280.0);
        let h = size[1].max(160.0);
        let inner_w = (w - PAD_X * 2.0).max(220.0);
        let btn_h = 28.0;
        let more_btn = [w - PAD_X - btn_h, 12.0, btn_h, btn_h];
        let eyedrop_btn = [more_btn[0] - 6.0 - btn_h, 12.0, btn_h, btn_h];
        let max_harmony_w = (eyedrop_btn[0] - PAD_X - 8.0).max(76.0);
        let harmony_btn = [
            PAD_X,
            12.0,
            harmony_label_w.clamp(76.0, max_harmony_w),
            btn_h,
        ];
        let ribbon_y = 52.0;
        let ribbon_h = (h - ribbon_y - 10.0).max(96.0);
        Self {
            harmony_btn,
            eyedrop_btn,
            more_btn,
            ribbon_rect: [PAD_X, ribbon_y, inner_w, ribbon_h],
        }
    }
}

/// Computes 5 seamless pixel-rounded vertical band rects inside `ribbon` (selected gets `0.30`).
#[must_use]
pub(crate) fn ribbon_band_rects(ribbon: [f32; 4], selected: usize) -> [[f32; 4]; 5] {
    let [rx, ry, rw, rh] = ribbon;
    let sel = selected.min(4);
    let mut acc = 0.0_f32;
    let mut prev_x = rx;
    let mut out = [[0.0; 4]; 5];
    for (i, slot) in out.iter_mut().enumerate() {
        let weight = if i == sel { 0.30 } else { 0.175 };
        acc += weight;
        let next_x = if i == 4 {
            rx + rw
        } else {
            (rx + rw * acc).round()
        };
        *slot = [prev_x, ry, (next_x - prev_x).max(1.0), rh];
        prev_x = next_x;
    }
    out
}

/// Shared geometry for the segmented inspector (`Adjust` / `Shades`) and bottom action row.
#[derive(Debug, Clone, Copy)]
pub(crate) struct BottomLayout {
    pub(crate) segmented_rect: [f32; 4],
    pub(crate) tracks: [[f32; 4]; 3],
    pub(crate) ramp_rect: [f32; 4],
    pub(crate) contrast_card: [f32; 4],
    pub(crate) gen_btn: [f32; 4],
    pub(crate) board_btn: [f32; 4],
}

impl BottomLayout {
    #[must_use]
    pub(crate) fn compute(size: [f32; 2]) -> Self {
        let w = size[0].max(280.0);
        let h = size[1].max(176.0);
        let inner_w = (w - PAD_X * 2.0).max(220.0);
        let seg_y = 8.0;
        let seg_h = 26.0;
        let btn_h = 34.0;
        let btn_y = (h - 14.0 - btn_h).max(seg_y + seg_h + 108.0);
        let body_top = seg_y + seg_h + 18.0;
        let body_span = (btn_y - 12.0 - body_top).max(100.0);

        let track_h = 7.0;
        let row_step = (body_span / 3.0).clamp(30.0, 38.0);
        let tracks = [0, 1, 2].map(|i| {
            let ty = body_top + (i as f32) * row_step + 15.0;
            [PAD_X, ty, inner_w, track_h]
        });

        let ramp_h = 38.0;
        let ramp_rect = [PAD_X, body_top - 4.0, inner_w, ramp_h];
        let contrast_y = ramp_rect[1] + ramp_h + 10.0;
        let contrast_h = 60.0_f32.min((btn_y - 10.0 - contrast_y).max(52.0));
        let contrast_card = [PAD_X, contrast_y, inner_w, contrast_h];

        let gap = 8.0;
        let gen_w = (inner_w - gap) * 0.56;
        let board_w = (inner_w - gap - gen_w).max(80.0);
        Self {
            segmented_rect: [PAD_X, seg_y, inner_w, seg_h],
            tracks,
            ramp_rect,
            contrast_card,
            gen_btn: [PAD_X, btn_y, gen_w, btn_h],
            board_btn: [PAD_X + gen_w + gap, btn_y, board_w, btn_h],
        }
    }
}
