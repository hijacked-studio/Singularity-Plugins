//! Unique layer/surface/region IDs, popover enums, and geometry constants for AI Chat.

pub(crate) const PANEL_ID: &str = "main";

// Geometry constants (logical pt).
pub(crate) const TOP_BAR_H: f32 = 40.0;
pub(crate) const SIDEBAR_W: f32 = 220.0;
pub(crate) const COMPOSER_DOCK_H: f32 = 82.0;
pub(crate) const COMPOSER_CHIP_H: f32 = 24.0;
pub(crate) const CHAT_PAD_X: f32 = 14.0;
pub(crate) const SIDEBAR_HEADER_H: f32 = 38.0;
pub(crate) const SIDEBAR_ROW_H: f32 = 38.0;

// Native header action IDs (unique across scene).
pub(crate) const HEADER_SIDEBAR_ID: u32 = 1;
pub(crate) const HEADER_NEW_CHAT_ID: u32 = 2;

// Disjoint KernelLayer IDs (unique across root, header_actions, and floating_layers).
pub(crate) const LAYER_ROOT: u32 = 10;
pub(crate) const LAYER_MAIN_COL: u32 = 11;
pub(crate) const LAYER_TOP_BAR: u32 = 12;
pub(crate) const LAYER_CHAT_VP: u32 = 13;
pub(crate) const LAYER_CHAT_SURFACE: u32 = 14;
pub(crate) const LAYER_COMPOSER_DOCK: u32 = 15;
pub(crate) const LAYER_COMPOSER_BG: u32 = 16;
pub(crate) const LAYER_COMPOSER_INPUT: u32 = 17;
pub(crate) const LAYER_COMPOSER_BTN: u32 = 18;
pub(crate) const LAYER_SIDEBAR_VP: u32 = 20;
pub(crate) const LAYER_SIDEBAR_SURFACE: u32 = 21;

pub(crate) const LAYER_FLOATING_BASE: u32 = 1000;
pub(crate) const LAYER_FLOATING_SPAN: u32 = 1000;
pub(crate) const LAYER_POPOVER_COL: u32 = 41;
pub(crate) const LAYER_POPOVER_HEADER: u32 = 42;
pub(crate) const LAYER_POPOVER_INPUT_BOX: u32 = 45;
pub(crate) const LAYER_POPOVER_INPUT_BG: u32 = 46;
pub(crate) const LAYER_POPOVER_INPUT: u32 = 47;
pub(crate) const LAYER_POPOVER_FOOTER: u32 = 48;
pub(crate) const LAYER_POPOVER_FRAME: u32 = 49;
pub(crate) const LAYER_POPOVER_ROOT: u32 = 50;
pub(crate) const LAYER_MORE_MENU_SURF: u32 = 51;
pub(crate) const LAYER_POPOVER_VP_BASE: u32 = 2000;
pub(crate) const LAYER_POPOVER_VP_SPAN: u32 = 10_000;

// SHDL Surface IDs.
pub(crate) const SURFACE_TOP_BAR: u32 = 1;
pub(crate) const SURFACE_CHAT: u32 = 2;
pub(crate) const SURFACE_COMPOSER_BG: u32 = 3;
pub(crate) const SURFACE_COMPOSER_BTN: u32 = 4;
pub(crate) const SURFACE_SIDEBAR: u32 = 5;
pub(crate) const SURFACE_POPOVER_HEADER: u32 = 6;
pub(crate) const SURFACE_POPOVER_LIST: u32 = 7;
pub(crate) const SURFACE_POPOVER_INPUT_BG: u32 = 8;
pub(crate) const SURFACE_POPOVER_FOOTER: u32 = 9;
pub(crate) const SURFACE_POPOVER_FRAME: u32 = 10;
pub(crate) const SURFACE_MORE_MENU: u32 = 11;

pub(crate) const MAX_VISIBLE_MODELS: usize = 450;

// Top bar regions (100..119).
pub(crate) const REG_PROVIDER_PILL: u32 = 100;
pub(crate) const REG_BOARD_AGENT_TOGGLE: u32 = 101;
pub(crate) const REG_MORE_MENU: u32 = 102;

// Composer regions (120..129).
pub(crate) const REG_SEND_STOP: u32 = 120;
pub(crate) const REG_CLEAR_SELECTION_CHIP: u32 = 121;

// Onboarding / empty state regions (200..219).
pub(crate) const REG_ONBOARD_ADD_KEY: u32 = 200;
pub(crate) const REG_ONBOARD_SWITCH_PROVIDER: u32 = 201;
pub(crate) const REG_STARTER_BASE: u32 = 210;

// Chat action dynamic ranges.
pub(crate) const REG_MSG_COPY_BASE: u32 = 1000;
pub(crate) const REG_ERROR_RETRY: u32 = 1990;
pub(crate) const REG_ERROR_SECRETS: u32 = 1991;
pub(crate) const REG_CODE_COPY_BASE: u32 = 2000;
pub(crate) const REG_TOOL_PILL_BASE: u32 = 3000;

// Sidebar regions (4000..4999).
pub(crate) const REG_SIDEBAR_NEW: u32 = 4000;
pub(crate) const REG_SIDEBAR_THREAD_BASE: u32 = 4100;
pub(crate) const REG_SIDEBAR_DEL_BASE: u32 = 4500;

// Provider & Model popover regions (5000..5499).
pub(crate) const REG_POP_TAB_PROVIDER: u32 = 5000;
pub(crate) const REG_POP_TAB_MODEL: u32 = 5001;
pub(crate) const REG_POP_REFRESH_MODELS: u32 = 5002;
pub(crate) const REG_POP_OPEN_SECRETS: u32 = 5003;
pub(crate) const REG_POP_APPLY_MODEL: u32 = 5004;
pub(crate) const REG_POP_PROVIDER_BASE: u32 = 5100;
pub(crate) const REG_POP_MODEL_BASE: u32 = 5200;
pub(crate) const REG_POP_PORT_BASE: u32 = 5800;

// More menu regions (6000..6019).
pub(crate) const REG_MORE_SECRETS: u32 = 6000;
pub(crate) const REG_MORE_REFRESH_BOARD: u32 = 6001;
pub(crate) const REG_MORE_COPY_CHAT: u32 = 6002;
pub(crate) const REG_MORE_SYSTEM_PROMPT: u32 = 6003;
pub(crate) const REG_MORE_CLEAR_THREAD: u32 = 6004;

// System prompt modal regions (6100..6110).
pub(crate) const REG_SYS_SAVE: u32 = 6100;
pub(crate) const REG_SYS_RESET: u32 = 6101;
pub(crate) const REG_SYS_CANCEL: u32 = 6102;

// Chat media card regions (7000..8999).
pub(crate) const REG_MEDIA_ADD_BASE: u32 = 7000;
pub(crate) const REG_MEDIA_FOCUS_BASE: u32 = 7500;
pub(crate) const REG_MEDIA_PLAY_BASE: u32 = 8000;
pub(crate) const REG_MEDIA_DRAG_BASE: u32 = 8500;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum PickerTab {
    #[default]
    Provider,
    Model,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum PopoverKind {
    #[default]
    None,
    ProviderPicker {
        tab: PickerTab,
    },
    MoreMenu,
    SystemPromptModal,
}

pub(crate) const STARTER_PROMPTS: [(&str, &str); 3] = [
    (
        "Map this board",
        "Summarize what's on this board and suggest clean next steps.",
    ),
    (
        "Create a flowchart",
        "Create a clean 5-step product launch flowchart near the center of the board.",
    ),
    (
        "Brainstorm ideas",
        "Create a mind map with 4 creative directions and 3 sub-ideas each.",
    ),
];
