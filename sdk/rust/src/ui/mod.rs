//! Forkable, 100% userland widget kit built exclusively on [`crate::kernel`] primitives
//! (`HudScene`, `FloatingLayer`, `ScrollViewport` sync groups, binary `SHDL` v1, `RawTextField`,
//! and `SetImeState`). Zero host widget changes are required to customize or replace any control.

mod code_editor;
mod combobox;
mod controls;
mod data_table;
mod data_table_paint;
mod menus;
mod radial_pie;
mod split_dock;
mod virtual_list;

use crate::kernel::{FloatingLayerBuilder, KernelLayerBuilder};

pub use code_editor::{CodeEditor, CodeEditorRenderArgs, CodeSpan, CodeTheme};
pub use combobox::{Combobox, ComboboxOption, ComboboxRenderArgs};
pub use controls::{
    ColorWheel, ColorWheelRenderArgs, Modal, ModalRenderArgs, NumberScrubber,
    NumberScrubberRenderArgs,
};
pub use data_table::{DataColumn, DataTable, DataTableRenderArgs, DataTableRow, SortDir};
pub use menus::{
    ContextMenu, ContextMenuRenderArgs, MenuBar, MenuBarItem, MenuBarRenderArgs, MenuItem,
};
pub use radial_pie::{RadialPieMenu, RadialPieRenderArgs, RadialSlice};
pub use split_dock::{SplitAxis, SplitDock, SplitDockRenderArgs, SplitNode};
pub use virtual_list::{VirtualList, VirtualListRenderArgs, VirtualRow};

/// Shared color theme for userland widgets (override any field to restyle completely).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UiTheme {
    pub panel_bg: [u8; 4],
    pub surface_bg: [u8; 4],
    pub surface_alt_bg: [u8; 4],
    pub hover_tint: [u8; 4],
    pub active_tint: [u8; 4],
    pub border: [u8; 4],
    pub text_primary: [u8; 4],
    pub text_muted: [u8; 4],
    pub accent: [u8; 4],
    pub accent_fg: [u8; 4],
    pub selection_bg: [u8; 4],
}

impl UiTheme {
    #[must_use]
    pub const fn dark() -> Self {
        Self {
            panel_bg: [26, 26, 30, 255],
            surface_bg: [36, 36, 42, 255],
            surface_alt_bg: [31, 31, 36, 255],
            hover_tint: [255, 255, 255, 22],
            active_tint: [127, 86, 217, 64],
            border: [62, 62, 72, 255],
            text_primary: [240, 240, 246, 255],
            text_muted: [152, 152, 166, 255],
            accent: [127, 86, 217, 255],
            accent_fg: [255, 255, 255, 255],
            selection_bg: [127, 86, 217, 80],
        }
    }

    #[must_use]
    pub const fn light() -> Self {
        Self {
            panel_bg: [245, 246, 250, 255],
            surface_bg: [255, 255, 255, 255],
            surface_alt_bg: [238, 240, 246, 255],
            hover_tint: [0, 0, 0, 14],
            active_tint: [105, 65, 198, 40],
            border: [208, 213, 221, 255],
            text_primary: [24, 24, 30, 255],
            text_muted: [102, 112, 133, 255],
            accent: [105, 65, 198, 255],
            accent_fg: [255, 255, 255, 255],
            selection_bg: [105, 65, 198, 56],
        }
    }
}

impl Default for UiTheme {
    fn default() -> Self {
        Self::dark()
    }
}

/// Output produced by rendering any userland widget.
#[derive(Debug, Clone)]
pub struct WidgetOutput {
    pub layer: KernelLayerBuilder,
    pub floating: Vec<FloatingLayerBuilder>,
    pub shdl: Vec<(u32, Vec<u8>)>,
    pub host_requests: Vec<String>,
}

impl WidgetOutput {
    #[must_use]
    pub fn simple(layer: KernelLayerBuilder, shdl: Vec<(u32, Vec<u8>)>) -> Self {
        Self {
            layer,
            floating: Vec::new(),
            shdl,
            host_requests: Vec::new(),
        }
    }
}
