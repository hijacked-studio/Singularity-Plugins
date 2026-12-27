//! Interactive button, popover, sidebar, and header action handlers for AI Chat.

use singularity_plugin_sdk::HostRequest;

use crate::hud::{EventEffect, HudState};
use crate::hud_agent::{
    fetch_provider_models, retry_last_prompt, send_prompt_text, stop_active_run,
    submit_user_message,
};
use crate::hud_media::{handle_media_click, stop_audio_if_in_thread};
use crate::hud_scene::FloatingDelta;
use crate::layout::{
    HEADER_NEW_CHAT_ID, HEADER_SIDEBAR_ID, MAX_VISIBLE_MODELS, PickerTab, PopoverKind,
    REG_BOARD_AGENT_TOGGLE, REG_CLEAR_SELECTION_CHIP, REG_CODE_COPY_BASE, REG_ERROR_RETRY,
    REG_ERROR_SECRETS, REG_MORE_CLEAR_THREAD, REG_MORE_COPY_CHAT, REG_MORE_MENU,
    REG_MORE_REFRESH_BOARD, REG_MORE_SECRETS, REG_MORE_SYSTEM_PROMPT, REG_MSG_COPY_BASE,
    REG_ONBOARD_ADD_KEY, REG_ONBOARD_SWITCH_PROVIDER, REG_POP_APPLY_MODEL, REG_POP_MODEL_BASE,
    REG_POP_OPEN_SECRETS, REG_POP_PORT_BASE, REG_POP_PROVIDER_BASE, REG_POP_REFRESH_MODELS,
    REG_POP_TAB_MODEL, REG_POP_TAB_PROVIDER, REG_PROVIDER_PILL, REG_SEND_STOP,
    REG_SIDEBAR_DEL_BASE, REG_SIDEBAR_NEW, REG_SIDEBAR_THREAD_BASE, REG_STARTER_BASE,
    REG_SYS_CANCEL, REG_SYS_RESET, REG_SYS_SAVE, REG_TOOL_PILL_BASE, STARTER_PROMPTS,
};
use crate::model::{ChatRole, ChatThread, MAX_THREADS};
use crate::providers::{LOCAL_PORTS, PROVIDERS};

pub(crate) fn handle_header_click(hud: &mut HudState, action_id: u32, eff: &mut EventEffect) {
    match action_id {
        HEADER_SIDEBAR_ID => {
            hud.settings.show_sidebar = !hud.settings.show_sidebar;
            eff.reqs.push(hud.persist_settings_req());
            eff.full = true;
        }
        HEADER_NEW_CHAT_ID => create_new_thread(hud, eff),
        _ => {}
    }
}

pub(crate) fn handle_region_click(hud: &mut HudState, rid: u32, eff: &mut EventEffect) {
    match rid {
        REG_PROVIDER_PILL => toggle_provider_popover(hud, eff),
        REG_BOARD_AGENT_TOGGLE => {
            hud.settings.board_tools_enabled = !hud.settings.board_tools_enabled;
            eff.reqs.push(hud.persist_settings_req());
            eff.patch = true;
        }
        REG_MORE_MENU => {
            if hud.popover == PopoverKind::MoreMenu {
                hud.close_popover(eff);
            } else {
                hud.open_popover(PopoverKind::MoreMenu, eff);
            }
        }
        REG_SEND_STOP => {
            if hud.is_busy() {
                stop_active_run(hud, eff);
            } else {
                submit_user_message(hud, eff);
            }
        }
        REG_CLEAR_SELECTION_CHIP => {
            hud.attach_selection = false;
            eff.patch = true;
        }
        REG_ONBOARD_ADD_KEY | REG_ERROR_SECRETS | REG_POP_OPEN_SECRETS | REG_MORE_SECRETS => {
            hud.close_popover(eff);
            eff.reqs.push(HostRequest::open_plugin_settings("secrets"));
            eff.patch = true;
        }
        REG_ONBOARD_SWITCH_PROVIDER => {
            hud.open_popover(
                PopoverKind::ProviderPicker {
                    tab: PickerTab::Provider,
                },
                eff,
            );
        }
        REG_ERROR_RETRY => retry_last_prompt(hud, eff),
        REG_SIDEBAR_NEW => create_new_thread(hud, eff),
        _ => handle_popover_or_dynamic_click(hud, rid, eff),
    }
}

fn handle_popover_or_dynamic_click(hud: &mut HudState, rid: u32, eff: &mut EventEffect) {
    match rid {
        REG_POP_TAB_PROVIDER => {
            hud.open_popover(
                PopoverKind::ProviderPicker {
                    tab: PickerTab::Provider,
                },
                eff,
            );
        }
        REG_POP_TAB_MODEL => open_model_tab(hud, eff),
        REG_POP_REFRESH_MODELS => fetch_provider_models(hud, eff),
        REG_POP_APPLY_MODEL => apply_custom_model_input(hud, eff),
        REG_MORE_REFRESH_BOARD => {
            hud.close_popover(eff);
            let br = hud.alloc_id();
            hud.pending_ops
                .push(crate::hud_agent::PendingHostOp::refresh_board(br));
            eff.reqs.push(HostRequest::read_board(br));
            eff.reqs.push(HostRequest::show_notice(
                "Refreshing board context…",
                "info",
            ));
            eff.patch = true;
        }
        REG_MORE_COPY_CHAT => copy_active_thread(hud, eff),
        REG_MORE_SYSTEM_PROMPT => {
            hud.popover_input = hud.settings.custom_system_prompt.clone();
            hud.open_popover(PopoverKind::SystemPromptModal, eff);
        }
        REG_MORE_CLEAR_THREAD => {
            stop_active_run(hud, eff);
            stop_audio_if_in_thread(hud, hud.settings.active_thread_id, eff);
            hud.active_thread_mut().messages.clear();
            hud.active_thread_mut().title = "New Chat".to_owned();
            hud.close_popover(eff);
            hud.chat_scroll_y = 0.0;
            eff.opts.reset_chat_scroll = true;
            eff.reqs.push(hud.persist_threads_req());
            eff.patch = true;
        }
        REG_SYS_SAVE => {
            hud.settings.custom_system_prompt = hud.popover_input.chars().take(4000).collect();
            hud.close_popover(eff);
            eff.reqs.push(hud.persist_settings_req());
            eff.patch = true;
        }
        REG_SYS_RESET => {
            hud.popover_input.clear();
            eff.patch = true;
            eff.opts.sync_popover_input = true;
        }
        REG_SYS_CANCEL => hud.close_popover(eff),
        _ => handle_indexed_click(hud, rid, eff),
    }
}

fn handle_indexed_click(hud: &mut HudState, rid: u32, eff: &mut EventEffect) {
    if (REG_STARTER_BASE..REG_STARTER_BASE + 3).contains(&rid) {
        let idx = (rid - REG_STARTER_BASE) as usize;
        if let Some((_, prompt)) = STARTER_PROMPTS.get(idx) {
            send_prompt_text(hud, (*prompt).to_owned(), eff);
        }
    } else if (REG_MSG_COPY_BASE..REG_MSG_COPY_BASE + 900).contains(&rid) {
        let idx = (rid - REG_MSG_COPY_BASE) as usize;
        if let Some(txt) = hud.cached_assistant_texts.get(idx).cloned() {
            let cid = hud.alloc_id();
            eff.reqs.push(HostRequest::clipboard_write(cid, &txt));
        }
    } else if (REG_CODE_COPY_BASE..REG_CODE_COPY_BASE + 900).contains(&rid) {
        let idx = (rid - REG_CODE_COPY_BASE) as usize;
        if let Some(code) = hud.cached_code_blocks.get(idx).cloned() {
            let cid = hud.alloc_id();
            eff.reqs.push(HostRequest::clipboard_write(cid, &code));
        }
    } else if (REG_TOOL_PILL_BASE..REG_TOOL_PILL_BASE + 900).contains(&rid) {
        let idx = (rid - REG_TOOL_PILL_BASE) as usize;
        if let Some(Some(fid)) = hud.cached_tool_focus_ids.get(idx) {
            eff.reqs.push(HostRequest::focus_element(*fid));
        }
    } else if (REG_SIDEBAR_THREAD_BASE..REG_SIDEBAR_THREAD_BASE + 100).contains(&rid) {
        let idx = (rid - REG_SIDEBAR_THREAD_BASE) as usize;
        if let Some(t) = hud.threads.get(idx) {
            hud.settings.active_thread_id = t.id;
            hud.auto_scroll = true;
            eff.reqs.push(hud.persist_settings_req());
            eff.full = true;
        }
    } else if (REG_SIDEBAR_DEL_BASE..REG_SIDEBAR_DEL_BASE + 100).contains(&rid) {
        delete_thread_at(hud, (rid - REG_SIDEBAR_DEL_BASE) as usize, eff);
    } else if (REG_POP_PROVIDER_BASE..REG_POP_PROVIDER_BASE + 50).contains(&rid) {
        let idx = (rid - REG_POP_PROVIDER_BASE) as usize;
        if let Some(p) = PROVIDERS.get(idx) {
            hud.settings.provider_id = p.id.to_owned();
            eff.reqs.push(hud.persist_settings_req());
            hud.reset_popover_scroll();
            open_model_tab(hud, eff);
        }
    } else if (REG_POP_MODEL_BASE..REG_POP_MODEL_BASE + MAX_VISIBLE_MODELS as u32).contains(&rid) {
        let idx = (rid - REG_POP_MODEL_BASE) as usize;
        if let Some(m) = hud.models_for_active().get(idx) {
            hud.settings.set_model_for_active(m);
            eff.reqs.push(hud.persist_settings_req());
            hud.close_popover(eff);
        }
    } else if handle_media_click(hud, rid, eff) {
    } else if (REG_POP_PORT_BASE..REG_POP_PORT_BASE + 16).contains(&rid) {
        let idx = (rid - REG_POP_PORT_BASE) as usize;
        if let Some(&port) = LOCAL_PORTS.get(idx) {
            hud.settings.local_port = port;
            eff.reqs.push(hud.persist_settings_req());
            eff.patch = true;
            eff.opts.floating = FloatingDelta::Upsert;
        }
    }
}

pub(crate) fn apply_custom_model_input(hud: &mut HudState, eff: &mut EventEffect) {
    let m = hud.popover_input.trim().to_owned();
    if !m.is_empty() {
        hud.settings.set_model_for_active(&m);
        eff.reqs.push(hud.persist_settings_req());
        hud.close_popover(eff);
    }
}

fn open_model_tab(hud: &mut HudState, eff: &mut EventEffect) {
    hud.popover_input = hud.settings.active_model().to_owned();
    hud.open_popover(
        PopoverKind::ProviderPicker {
            tab: PickerTab::Model,
        },
        eff,
    );
    let has_live = hud
        .live_models
        .iter()
        .any(|(p, list)| p == &hud.settings.provider_id && !list.is_empty());
    if hud.has_active_key() && !has_live && !hud.is_fetching_models() {
        fetch_provider_models(hud, eff);
    }
}

fn toggle_provider_popover(hud: &mut HudState, eff: &mut EventEffect) {
    if matches!(hud.popover, PopoverKind::ProviderPicker { .. }) {
        hud.close_popover(eff);
    } else {
        hud.popover_input = hud.settings.active_model().to_owned();
        hud.open_popover(
            PopoverKind::ProviderPicker {
                tab: PickerTab::Provider,
            },
            eff,
        );
    }
}

fn create_new_thread(hud: &mut HudState, eff: &mut EventEffect) {
    stop_active_run(hud, eff);
    let tid = hud.alloc_id();
    hud.threads.insert(0, ChatThread::new(tid));
    if hud.threads.len() > MAX_THREADS {
        hud.threads.truncate(MAX_THREADS);
    }
    hud.settings.active_thread_id = tid;
    hud.chat_scroll_y = 0.0;
    hud.auto_scroll = true;
    eff.reqs.push(hud.persist_settings_req());
    eff.reqs.push(hud.persist_threads_req());
    eff.full = true;
}

fn delete_thread_at(hud: &mut HudState, idx: usize, eff: &mut EventEffect) {
    if hud.threads.len() <= 1 || idx >= hud.threads.len() {
        return;
    }
    let removed = hud.threads.remove(idx);
    stop_audio_if_in_thread(hud, removed.id, eff);
    if removed.id == hud.settings.active_thread_id {
        stop_active_run(hud, eff);
        hud.settings.active_thread_id = hud.threads[0].id;
    }
    eff.reqs.push(hud.persist_settings_req());
    eff.reqs.push(hud.persist_threads_req());
    eff.full = true;
}

fn copy_active_thread(hud: &mut HudState, eff: &mut EventEffect) {
    let mut transcript = String::new();
    for m in &hud.active_thread().messages {
        match m.role {
            ChatRole::User => {
                transcript.push_str("User: ");
                transcript.push_str(&m.text);
                transcript.push_str("\n\n");
            }
            ChatRole::Assistant if !m.text.is_empty() => {
                transcript.push_str("Assistant: ");
                transcript.push_str(&m.text);
                transcript.push_str("\n\n");
            }
            _ => {}
        }
    }
    let cid = hud.alloc_id();
    eff.reqs
        .push(HostRequest::clipboard_write(cid, transcript.trim()));
    hud.close_popover(eff);
}
