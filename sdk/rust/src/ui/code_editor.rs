//! Custom `SHDL`-rendered `CodeEditor` with gutter sync (`scroll_sync_group_y`), syntax spans,
//! monospace runs, caret positioning, and guest-controlled `SetImeState` composition.

use crate::kernel::{
    FlexBoxOpts, FlexDirection, HitRegionBuilder, HitSemantics, HitSemanticsRole, HitShape,
    ImePurpose, ImeStateSpec, KernelLayerBuilder, LayerStyle, SHDL_TEXT_FLAG_MONOSPACE,
    ScrollViewportOpts, ScrollbarPolicy, ShapedTextSpec, ShdlWriter, UiSize, UiTextAlign,
};
use crate::protocol::HostRequest;
use crate::spdl_types::CursorKind;
use crate::ui::{UiTheme, WidgetOutput};

#[derive(Debug, Clone)]
pub struct CodeSpan {
    pub line: usize,
    pub col_start: usize,
    pub col_end: usize,
    pub color: [u8; 4],
}

#[derive(Debug, Clone, Copy)]
pub struct CodeTheme {
    pub bg: [u8; 4],
    pub gutter_bg: [u8; 4],
    pub line_num: [u8; 4],
    pub caret: [u8; 4],
    pub preedit_bg: [u8; 4],
}

impl Default for CodeTheme {
    fn default() -> Self {
        Self {
            bg: [22, 22, 27, 255],
            gutter_bg: [28, 28, 34, 255],
            line_num: [110, 114, 130, 255],
            caret: [130, 170, 255, 255],
            preedit_bg: [127, 86, 217, 72],
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct CodeEditorRenderArgs {
    pub base_layer_id: u32,
    pub base_surface_id: u32,
    pub revision: u64,
    pub viewport_size: [f32; 2],
    pub sync_group_y: u16,
}

#[derive(Debug, Clone)]
pub struct CodeEditor {
    pub lines: Vec<String>,
    pub caret: (usize, usize),
    pub preedit: String,
    pub font_size: f32,
    pub char_advance: f32,
    pub line_height: f32,
    pub gutter_width: f32,
    pub scroll_offset: [f32; 2],
    pub focused: bool,
    pub code_theme: CodeTheme,
}

impl CodeEditor {
    #[must_use]
    pub fn new(text: &str) -> Self {
        let lines: Vec<String> = if text.is_empty() {
            vec![String::new()]
        } else {
            text.split('\n').map(str::to_owned).collect()
        };
        Self {
            lines,
            caret: (0, 0),
            preedit: String::new(),
            font_size: 13.0,
            char_advance: 7.8,
            line_height: 20.0,
            gutter_width: 44.0,
            scroll_offset: [0.0, 0.0],
            focused: true,
            code_theme: CodeTheme::default(),
        }
    }

    #[must_use]
    pub fn text(&self) -> String {
        self.lines.join("\n")
    }

    /// Computes exact caret rectangle in panel-local logical points relative to editor origin.
    #[must_use]
    pub fn caret_rect(&self, origin: [f32; 2]) -> [f32; 4] {
        let (line, col) = self.caret;
        let x = origin[0] + self.gutter_width + (col as f32) * self.char_advance
            - self.scroll_offset[0];
        let y = origin[1] + (line as f32) * self.line_height - self.scroll_offset[1];
        [x.max(origin[0]), y.max(origin[1]), 2.0, self.line_height]
    }

    /// Emits `HostRequest::set_ime_state` matching the editor's active caret and surrounding text.
    #[must_use]
    pub fn ime_request(&self, panel_id: Option<&str>, origin: [f32; 2]) -> String {
        let line_text = self.lines.get(self.caret.0).map_or("", String::as_str);
        let byte_off = line_text
            .char_indices()
            .nth(self.caret.1)
            .map_or(line_text.len(), |(b, _)| b) as u32;
        HostRequest::set_ime_state(
            panel_id,
            &ImeStateSpec {
                active: self.focused,
                cursor_rect: self.caret_rect(origin),
                purpose: ImePurpose::Code,
                surrounding_text: Some(line_text),
                selection_utf8: Some([byte_off, byte_off]),
            },
        )
    }

    pub fn apply_ime_preedit(&mut self, text: &str) {
        self.preedit = text.to_owned();
    }

    pub fn apply_ime_commit(&mut self, text: &str) {
        self.preedit.clear();
        self.insert_text(text);
    }

    pub fn insert_text(&mut self, text: &str) {
        if self.lines.is_empty() {
            self.lines.push(String::new());
        }
        let line_idx = self.caret.0.min(self.lines.len() - 1);
        let line = &mut self.lines[line_idx];
        let byte_idx = line
            .char_indices()
            .nth(self.caret.1)
            .map_or(line.len(), |(b, _)| b);
        if text == "\n" {
            let tail = line.split_off(byte_idx);
            self.lines.insert(line_idx + 1, tail);
            self.caret = (line_idx + 1, 0);
        } else {
            line.insert_str(byte_idx, text);
            self.caret.1 = self.caret.1.saturating_add(text.chars().count());
        }
    }

    pub fn apply_backspace(&mut self) {
        let (li, col) = self.caret;
        if col > 0
            && let Some(line) = self.lines.get_mut(li)
        {
            if let Some((b, _)) = line.char_indices().nth(col - 1) {
                let _ = line.remove(b);
                self.caret.1 -= 1;
            }
        } else if li > 0 && li < self.lines.len() {
            let removed = self.lines.remove(li);
            let prev_len = self.lines[li - 1].chars().count();
            self.lines[li - 1].push_str(&removed);
            self.caret = (li - 1, prev_len);
        }
    }

    #[must_use]
    pub fn render(
        &self,
        args: &CodeEditorRenderArgs,
        panel_id: Option<&str>,
        origin: [f32; 2],
        spans: &[CodeSpan],
        theme: &UiTheme,
    ) -> WidgetOutput {
        let total_h = (self.lines.len().max(1) as f32) * self.line_height + 16.0;
        let max_cols = self
            .lines
            .iter()
            .map(|l| l.chars().count())
            .max()
            .unwrap_or(20);
        let body_w = ((max_cols as f32 + 4.0) * self.char_advance).max(args.viewport_size[0]);
        let (gutter, body) = self.paint_surfaces(total_h, body_w, spans, theme);
        let root = self.build_layer_tree(args, total_h, body_w);
        WidgetOutput {
            layer: root,
            floating: Vec::new(),
            shdl: vec![
                (args.base_surface_id, gutter),
                (args.base_surface_id + 1, body),
            ],
            host_requests: vec![self.ime_request(panel_id, origin)],
        }
    }

    fn paint_surfaces(
        &self,
        total_h: f32,
        body_w: f32,
        spans: &[CodeSpan],
        theme: &UiTheme,
    ) -> (Vec<u8>, Vec<u8>) {
        let (mut gutter, mut body) = (ShdlWriter::new(), ShdlWriter::new());
        gutter.fill_rect(
            [0.0, 0.0, self.gutter_width, total_h],
            self.code_theme.gutter_bg,
        );
        body.fill_rect([0.0, 0.0, body_w, total_h], self.code_theme.bg);
        for (i, line) in self.lines.iter().enumerate() {
            let y = (i as f32) * self.line_height;
            gutter.shaped_text(&ShapedTextSpec {
                pos: [self.gutter_width - 8.0, y + 3.0],
                text: &(i + 1).to_string(),
                font_size: self.font_size - 1.0,
                weight: 400,
                flags: SHDL_TEXT_FLAG_MONOSPACE,
                font_asset: None,
                color: self.code_theme.line_num,
                max_width: None,
                align: UiTextAlign::Right,
            });
            let line_color = spans
                .iter()
                .find(|s| s.line == i)
                .map_or(theme.text_primary, |s| s.color);
            body.shaped_text(&ShapedTextSpec {
                pos: [6.0, y + 3.0],
                text: line,
                font_size: self.font_size,
                weight: 400,
                flags: SHDL_TEXT_FLAG_MONOSPACE,
                font_asset: None,
                color: line_color,
                max_width: None,
                align: UiTextAlign::Left,
            });
        }
        self.paint_caret_and_preedit(&mut body, theme);
        (gutter.finish(), body.finish())
    }

    fn paint_caret_and_preedit(&self, body: &mut ShdlWriter, theme: &UiTheme) {
        let cx = 6.0 + (self.caret.1 as f32) * self.char_advance;
        let cy = (self.caret.0 as f32) * self.line_height;
        if !self.preedit.is_empty() {
            let pw = (self.preedit.chars().count() as f32) * self.char_advance;
            body.fill_rect(
                [cx, cy, pw.max(8.0), self.line_height],
                self.code_theme.preedit_bg,
            );
            body.shaped_text(&ShapedTextSpec {
                pos: [cx, cy + 3.0],
                text: &self.preedit,
                font_size: self.font_size,
                weight: 400,
                flags: SHDL_TEXT_FLAG_MONOSPACE,
                font_asset: None,
                color: theme.text_primary,
                max_width: None,
                align: UiTextAlign::Left,
            });
        }
        if self.focused {
            body.fill_rect(
                [cx, cy + 2.0, 2.0, self.line_height - 4.0],
                self.code_theme.caret,
            );
        }
    }

    fn build_layer_tree(
        &self,
        args: &CodeEditorRenderArgs,
        total_h: f32,
        body_w: f32,
    ) -> KernelLayerBuilder {
        let b = args.base_layer_id;
        let s = args.base_surface_id;
        let body_hit = HitRegionBuilder::new(9001, HitShape::Rect([0.0, 0.0, body_w, total_h]))
            .cursor(CursorKind::Text)
            .semantics(HitSemantics::labeled(
                HitSemanticsRole::TextInput,
                "Code Editor",
            ));
        let gutter_vp = KernelLayerBuilder::scroll_viewport(
            b + 1,
            ScrollViewportOpts {
                vertical: true,
                horizontal: false,
                virtual_content_size: Some([self.gutter_width, total_h]),
                scrollbar: ScrollbarPolicy::Hidden,
                scroll_offset: Some([0.0, self.scroll_offset[1]]),
                scroll_sync_group_x: None,
                scroll_sync_group_y: Some(args.sync_group_y),
            },
        )
        .style(
            LayerStyle::default()
                .width(UiSize::Px(self.gutter_width))
                .height(UiSize::Fill),
        )
        .child(
            KernelLayerBuilder::draw_surface_shdl(b + 2, s, args.revision, &[]).style(
                LayerStyle::default()
                    .width(UiSize::Px(self.gutter_width))
                    .height(UiSize::Px(total_h)),
            ),
        );
        let body_vp = KernelLayerBuilder::scroll_viewport(
            b + 3,
            ScrollViewportOpts {
                vertical: true,
                horizontal: true,
                virtual_content_size: Some([body_w, total_h]),
                scrollbar: ScrollbarPolicy::Auto,
                scroll_offset: Some(self.scroll_offset),
                scroll_sync_group_x: None,
                scroll_sync_group_y: Some(args.sync_group_y),
            },
        )
        .style(
            LayerStyle::default()
                .width(UiSize::Fill)
                .height(UiSize::Fill)
                .flex_grow(1.0),
        )
        .child(
            KernelLayerBuilder::draw_surface_shdl(b + 4, s + 1, args.revision, &[body_hit]).style(
                LayerStyle::default()
                    .width(UiSize::Px(body_w))
                    .height(UiSize::Px(total_h)),
            ),
        );
        KernelLayerBuilder::flex_box(
            b,
            &FlexBoxOpts {
                direction: FlexDirection::Row,
                ..FlexBoxOpts::default()
            },
        )
        .style(LayerStyle::fill())
        .child(gutter_vp)
        .child(body_vp)
    }
}
