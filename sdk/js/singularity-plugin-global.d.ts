// Ambient global declarations for script-mode TypeScript plugins (`script_entry = "plugin.js"`).
// Auto-embedded by `singularity-plugin new --lang ts` (zero drift with `@singularity/plugin-sdk` v2.0.0).
declare namespace SingularitySDK {
  type Vec2 = [number, number];
  type Vec4 = [number, number, number, number];
  type Rect = [number, number, number, number];
  type Rgba8 = [number, number, number, number];
  type Affine2D = [number, number, number, number, number, number];
  type PluginIdValue = number | string;

  const ThemeToken: {
    readonly CanvasBg: 0; readonly ElementBg: 1; readonly ElementText: 2; readonly UiAccent: 3;
    readonly UiBorder: 4; readonly UiIcon: 5; readonly ElementHighlight: 6; readonly Connector: 7;
  };
  type ThemeToken = (typeof ThemeToken)[keyof typeof ThemeToken];
  type ThemeTokenName = 'CanvasBg' | 'ElementBg' | 'ElementText' | 'UiAccent' | 'UiBorder' | 'UiIcon' | 'ElementHighlight' | 'Connector';
  type UiThemeToken =
    | 'panel_bg' | 'panel_surface' | 'panel_border' | 'text_primary' | 'text_muted'
    | 'accent' | 'accent_fg' | 'danger' | 'warning' | 'success'
    | 'canvas_bg' | 'input_bg' | 'hover_bg' | 'selection_bg' | 'divider';

  const BorderStyle: { readonly Solid: 0; readonly Dashed: 1; readonly Dotted: 2 };
  const MaskKind: { readonly None: 0; readonly Rectangle: 1; readonly Circle: 2 };
  const TextAlign: { readonly Left: 0; readonly Center: 1; readonly Right: 2 };
  const CursorKind: {
    readonly Default: 0; readonly Pointer: 1; readonly Text: 2; readonly Grab: 3;
    readonly Crosshair: 4; readonly NotAllowed: 5; readonly Grabbing: 6; readonly Move: 7;
    readonly ResizeHorizontal: 8; readonly ResizeVertical: 9; readonly ResizeNwSe: 10;
    readonly ResizeNeSw: 11; readonly ZoomIn: 12; readonly ZoomOut: 13; readonly None: 14;
  };
  type CursorKindName =
    | 'Default' | 'Pointer' | 'Text' | 'Grab' | 'Crosshair' | 'NotAllowed' | 'Grabbing' | 'Move'
    | 'ResizeHorizontal' | 'ResizeVertical' | 'ResizeNwSe' | 'ResizeNeSw' | 'ZoomIn' | 'ZoomOut' | 'None'
    | 'default' | 'pointer' | 'text' | 'grab' | 'crosshair' | 'not_allowed' | 'grabbing' | 'move'
    | 'resize_horizontal' | 'resize_vertical' | 'resize_nw_se' | 'resize_ne_sw' | 'zoom_in' | 'zoom_out' | 'none';
  const SurfaceKind: { readonly PixelSurface: 0; readonly WgslShader: 1 };
  const HitRegionFlags: { readonly Drag: 1; readonly Wheel: 2 };
  const TextFlags: { readonly VAlignTop: 1; readonly VAlignBottom: 2; readonly Italic: 4; readonly Monospace: 8; readonly NoWrap: 16 };
  const ShdlTextFlags: { readonly Italic: 1; readonly Monospace: 2; readonly Underline: 4; readonly Strikethrough: 8 };
  const SurfaceFlags: { readonly ExplicitRadius: 256 };
  const LogLevel: { readonly Debug: 0; readonly Info: 1; readonly Warn: 2; readonly Error: 3 };
  function log(level: number, msg: unknown): void;

  interface ColorSpec { readonly tag: 0 | 1; readonly v: readonly [number, number, number, number]; }
  type ToolColorSpec = { Rgba: Rgba8 } | { ThemeToken: ThemeTokenName };
  type PluginToolPreviewShape =
    | { kind: 'rect'; rect: Rect; stroke_width: number; dashed?: boolean; stroke: ToolColorSpec; fill?: ToolColorSpec }
    | { kind: 'line'; from: Vec2; to: Vec2; stroke_width: number; dashed?: boolean; color: ToolColorSpec }
    | { kind: 'polyline'; points: Vec2[]; stroke_width: number; dashed?: boolean; color: ToolColorSpec }
    | { kind: 'circle'; center: Vec2; radius: number; stroke_width: number; stroke: ToolColorSpec; fill?: ToolColorSpec }
    | { kind: 'label'; pos: Vec2; text: string; color: ToolColorSpec };

  type KernelTextureRef =
    | { kind: 'white' }
    | { kind: 'dynamic_surface'; surface_id: number }
    | { kind: 'shader_output'; shader_id: number }
    | { kind: 'package_asset'; path: string }
    | { kind: 'blob'; blob_ref: string };
  type TextureFilterMode = 'linear' | 'nearest';
  type PanelDockSide = 'left' | 'right' | 'top' | 'bottom';
  type ResizeEdge = 'n' | 's' | 'e' | 'w' | 'nw' | 'ne' | 'sw' | 'se';
  type UiPanelAnchor =
    | 'top_left' | 'top_center' | 'top_right' | 'bottom_left' | 'bottom_center' | 'bottom_right' | 'center'
    | { offset: { x: number; y: number } }
    | { beside_panel: { target_panel_id: string; side: PanelDockSide; gap?: number } };
  type HudAudioSource =
    | { kind: 'asset'; path: string }
    | { kind: 'blob'; blob_ref: string }
    | { kind: 'pcm_f32'; sample_rate: number; channels: 1 | 2; samples_base64: string }
    | { kind: 'pcm_i16'; sample_rate: number; channels: 1 | 2; samples_base64: string };
  interface MeasureTextItem { text: string; font_size: number; monospace?: boolean; font_asset?: string; max_width?: number; query_x?: number; }
  interface HudShaderRegisterSpec {
    shader_id: number; wgsl_source: string; width: number; height: number; target_fps?: number;
    params0?: Vec4; params1?: Vec4; extra_params?: Vec4[];
    input_a?: KernelTextureRef; input_b?: KernelTextureRef; filter?: TextureFilterMode;
  }
  interface HudShaderUniformUpdate {
    shader_id: number; params0?: Vec4; params1?: Vec4; extra_params?: Vec4[];
    input_a?: KernelTextureRef; input_b?: KernelTextureRef;
  }

  interface GradientStop { offset: number; rgba: Rgba8; }
  type KernelPaint =
    | { kind: 'solid'; rgba: Rgba8 }
    | { kind: 'linear_gradient'; p0: Vec2; p1: Vec2; stops: GradientStop[] }
    | { kind: 'radial_gradient'; center: Vec2; radius: number; stops: GradientStop[] }
    | { kind: 'conic_gradient'; center: Vec2; start_angle: number; stops: GradientStop[] };
  type PathCommand =
    | { op: 'move_to'; p: Vec2 } | { op: 'line_to'; p: Vec2 } | { op: 'quad_to'; ctrl: Vec2; to: Vec2 }
    | { op: 'cubic_to'; ctrl1: Vec2; ctrl2: Vec2; to: Vec2 }
    | { op: 'arc_to'; center: Vec2; radius: number; start_angle: number; end_angle: number } | { op: 'close' };
  interface StrokeStyle { width: number; paint: KernelPaint; cap?: 'butt' | 'round' | 'square'; join?: 'miter' | 'round' | 'bevel'; dash?: number[]; }
  interface ShapedTextSpec { pos: Vec2; text: string; font_size: number; weight?: number; flags?: number; font_asset?: string; color: Rgba8; max_width?: number; align?: 'left' | 'center' | 'right'; }
  interface VectorPathSpec { content_hash: number | bigint; commands: PathCommand[]; fill_rule?: 'non_zero' | 'even_odd'; fill?: KernelPaint; stroke?: StrokeStyle; }
  type DrawCommand =
    | { op: 'rect'; rect: Rect; fill?: KernelPaint; stroke?: StrokeStyle }
    | { op: 'rounded_rect'; rect: Rect; radius: number; fill?: KernelPaint; stroke?: StrokeStyle }
    | { op: 'vector_path'; spec: VectorPathSpec }
    | { op: 'line'; p0: Vec2; p1: Vec2; width: number; rgba: Rgba8 }
    | { op: 'text'; spec: ShapedTextSpec }
    | { op: 'push_transform'; matrix: Affine2D } | { op: 'pop_transform' }
    | { op: 'push_clip_rect'; rect: Rect } | { op: 'push_clip_rounded'; rect: Rect; radius: number } | { op: 'pop_clip' };
  type DrawPayload = { kind: 'shdl_surface'; surface_id: number; revision: number } | { kind: 'inline'; commands: DrawCommand[] };

  interface ShdlVertex { pos: Vec2; uv: Vec2; rgba: Rgba8; }
  interface ShdlVertexSoA { positions: Float32Array | number[]; uvs?: Float32Array | number[]; colors: Uint8Array | number[]; }
  interface ShdlBatchQuad { rect: Rect; uv_rect?: Rect; rgba?: Rgba8; radius?: number; }
  interface ShdlBatchLine { p0: Vec2; p1: Vec2; rgba?: Rgba8; width?: number; }

  interface PluginSurfacePatch { background?: string; background_end?: string; border_color?: string; border_width?: number; border_style?: 'solid' | 'dashed' | 'dotted'; corner_radius?: number; opacity?: number; shadow?: boolean; }
  interface PluginTextStylePatch { font_family?: string; font_size?: number; color?: string; bold?: boolean; italic?: boolean; underline?: boolean; strikethrough?: boolean; align?: 'left' | 'center' | 'right'; line_height?: number; }
  interface PluginPortSpec { name: string; direction: 'input' | 'output' | 'bidirectional'; value_kind: 'any' | 'number' | 'text' | 'bool' | 'json' | 'color'; label?: string; }
  interface PluginElementCaps { rotatable?: boolean; aspect_locked_by_default?: boolean; min_width?: number; min_height?: number; connectable?: boolean; ports?: PluginPortSpec[]; }
  interface PluginFallbackSummary { title: string; subtitle?: string; searchable_text?: string; accent_color?: { readonly r: number; readonly g: number; readonly b: number; readonly a: number } | null; preview_blob_ref?: string | null; }
  type PluginCreateKind = 'frame' | 'checklist' | 'kanban' | 'table' | 'doc' | 'image' | 'video' | 'audio' | 'file_card' | 'model3d' | 'draw' | 'color_swatch';
  type ShapeKindName =
    | 'rectangle' | 'rounded_rectangle' | 'circle' | 'ellipse' | 'triangle' | 'right_triangle' | 'diamond' | 'parallelogram' | 'pentagon' | 'hexagon' | 'octagon' | 'cylinder' | 'star' | 'arrow' | 'double_arrow' | 'trapezoid' | 'speech_bubble' | 'cloud' | 'cross' | 'left_brace' | 'right_brace' | 'chevron_right' | 'tag_right' | 'heart' | 'lightning' | 'ring' | 'shield' | 'sparkle' | 'teardrop'
    | 'flow_decision' | 'flow_data' | 'flow_database' | 'flow_terminal' | 'flow_predefined' | 'flow_preparation' | 'flow_manual_input' | 'flow_manual_op' | 'flow_delay' | 'flow_display' | 'flow_merge' | 'flow_or' | 'uml_actor' | 'uml_package' | 'uml_component' | 'uml_node' | 'uml_note';
  type AnchorSide = 'top' | 'right' | 'bottom' | 'left';
  type ConnectorLineStyle = 'solid' | 'dashed' | 'dotted';
  type ConnectorArrowEnd = 'none' | 'arrow' | 'point_arrow' | 'diamond' | 'circle';
  type PluginLayerOp =
    | { action: 'create'; name: string }
    | { action: 'rename'; layer_id: PluginIdValue; name: string }
    | { action: 'set_visible'; layer_id: PluginIdValue; visible: boolean }
    | { action: 'set_locked'; layer_id: PluginIdValue; locked: boolean }
    | { action: 'reorder'; layer_id: PluginIdValue; index: number };

  interface HudWindowStyle { chrome?: 'standard' | 'compact' | 'frameless'; transparent?: boolean; pass_through_unhit?: boolean; corner_radius?: number; show_border?: boolean; show_shadow?: boolean; }
  interface HudHeaderAction { id: number; icon: string; icon_asset?: string; tooltip?: string; active?: boolean; disabled?: boolean; }
  interface HudSceneInputConfig { wants_keyboard?: boolean; intercept_shortcuts?: Array<'undo' | 'find' | 'save' | 'clipboard'>; accept_os_files?: boolean; accept_extensions?: string[]; }
  type HitShape =
    | { kind: 'rect'; rect: Rect } | { kind: 'rounded_rect'; rect: Rect; radius: number }
    | { kind: 'circle'; center: Vec2; radius: number } | { kind: 'polygon'; points: Vec2[] }
    | { kind: 'polyline'; points: Vec2[]; half_width: number }
    | { kind: 'cubic_bezier'; p0: Vec2; p1: Vec2; p2: Vec2; p3: Vec2; half_width: number };
  type HitRole = { kind: 'interactive' } | { kind: 'pass_through' } | { kind: 'window_drag' } | { kind: 'window_resize'; edge: ResizeEdge };
  interface HitSemantics { role: 'button' | 'checkbox' | 'slider' | 'text_input' | 'cell' | 'tab' | 'menu_item'; label: string; value?: string; checked?: boolean; }
  interface KernelHitRegion { region_id: number; shape: HitShape; role?: HitRole; cursor?: CursorKindName | number; hover_tint?: Rgba8; active_tint?: Rgba8; tooltip?: string; semantics?: HitSemantics; }
  type UiSize = { kind: 'auto' } | { kind: 'px'; value: number } | { kind: 'percent'; value: number } | { kind: 'fill' };
  type ClipShape = { kind: 'none' } | { kind: 'rect' } | { kind: 'rounded_rect'; radius: number };
  interface StackPos { left?: number; top?: number; right?: number; bottom?: number; z_index?: number; }
  interface LayerStyle { width?: UiSize; height?: UiSize; min_width?: number; max_width?: number; min_height?: number; max_height?: number; flex_grow?: number; flex_shrink?: number; padding?: [number, number, number, number]; opacity?: number; transform?: Affine2D; clip?: ClipShape; position?: StackPos; }
  type GridTrack = { kind: 'px'; value: number } | { kind: 'fr'; value: number } | { kind: 'auto' };
  interface RawTextFieldSpec { value?: string; placeholder?: string; font_size?: number; font_asset?: string; monospace?: boolean; color?: Rgba8; caret_color?: Rgba8; selection_color?: Rgba8; multiline?: boolean; password?: boolean; read_only?: boolean; intercept_keys?: string[]; }
  type KernelLayerKind =
    | { type: 'flex_box'; direction?: 'row' | 'column' | 'wrap' | 'grid'; gap?: Vec2; column_tracks?: GridTrack[]; justify?: 'start' | 'center' | 'end' | 'stretch' | 'space_between'; align?: 'start' | 'center' | 'end' | 'stretch' | 'space_between' }
    | { type: 'stack_box' }
    | { type: 'scroll_viewport'; vertical?: boolean; horizontal?: boolean; virtual_content_size?: Vec2; scrollbar?: 'auto' | 'hidden' | 'custom'; scroll_offset?: Vec2; scroll_sync_group_x?: number; scroll_sync_group_y?: number }
    | { type: 'camera_viewport'; offset?: Vec2; zoom?: number; min_zoom?: number; max_zoom?: number; lock_x?: boolean; lock_y?: boolean; scroll_sync_group_x?: number; scroll_sync_group_y?: number }
    | { type: 'draw_surface'; surface_id: number; payload: DrawPayload; hit_regions?: KernelHitRegion[] }
    | ({ type: 'raw_text_field' } & RawTextFieldSpec);
  interface KernelLayer { id: number; kind: KernelLayerKind; style?: LayerStyle; children?: KernelLayer[]; }
  type FloatingAnchor = { kind: 'panel_rect'; rect: Rect } | { kind: 'cursor' } | { kind: 'panel_modal' } | { kind: 'viewport_center' };
  type FloatingBackdrop = { kind: 'none' } | { kind: 'click_outside_dismiss' } | { kind: 'scrim'; color: Rgba8; dismiss?: boolean };
  interface HudFloatingLayer { layer_id: number; anchor: FloatingAnchor; placement?: 'bottom_start' | 'bottom' | 'top' | 'left' | 'right' | 'center_overlap'; offset?: Vec2; width: number; height: number; auto_flip?: boolean; transparent?: boolean; backdrop?: FloatingBackdrop; focus_policy?: 'passive' | 'preserve_owner_focus' | 'trap_focus'; root: KernelLayer; }
  interface HudScene { panel_id: string; title: string; pill_badge?: string; pill_badge_tone?: 'neutral' | 'accent' | 'success' | 'warning' | 'danger'; window_style?: HudWindowStyle; header_actions?: HudHeaderAction[]; floating_layers?: HudFloatingLayer[]; input?: HudSceneInputConfig; root: KernelLayer; }
  type CloudFileSyncState = 'local_only' | 'synced' | 'dirty' | 'conflict';
  interface CloudFileEntry { path: string; is_dir: boolean; size_bytes: number; modified_time: string; etag?: string; sync_state: CloudFileSyncState; }
  interface CloudFileConflictInfo { path: string; local_modified_time: string; remote_modified_time: string; remote_content: string; }

  type PluginBoardOp =
    | { kind: 'create_mindmap_tree'; root_title: string; branches: Array<{ title: string; children?: string[] }> }
    | { kind: 'create_sticky_note'; text: string; offset_x?: number; offset_y?: number; world_coords?: boolean; surface?: PluginSurfacePatch; text_style?: PluginTextStylePatch }
    | { kind: 'create_markdown_note_card'; title: string; markdown: string; vault_path?: string | null; offset_x?: number; offset_y?: number; x?: number; y?: number }
    | { kind: 'create_plugin_element'; plugin_id: string; element_type: string; x?: number; y?: number; world_coords?: boolean; w: number; h: number; state: Record<string, unknown>; fallback: PluginFallbackSummary; caps?: PluginElementCaps }
    | { kind: 'create_url_card'; url: string; title: string; description?: string; x?: number; y?: number; world_coords?: boolean; w?: number; h?: number }
    | { kind: 'create_text_card'; content: string; x?: number; y?: number; world_coords?: boolean; w: number; h: number; font_size?: number; surface?: PluginSurfacePatch; text_style?: PluginTextStylePatch }
    | { kind: 'create_shape_card'; shape_kind: ShapeKindName | string; content: string; x?: number; y?: number; world_coords?: boolean; w: number; h: number; surface?: PluginSurfacePatch; text_style?: PluginTextStylePatch }
    | { kind: 'create_element'; element_kind: PluginCreateKind; x?: number; y?: number; world_coords?: boolean; w: number; h: number; content?: string; title?: string; subtitle?: string; color?: string; asset_ref?: string; items?: Array<{ content: string; completed?: boolean }>; columns?: string[]; rows?: string[][]; points?: Vec2[]; stroke_width?: number; surface?: PluginSurfacePatch; text_style?: PluginTextStylePatch }
    | { kind: 'update_element'; element_id: PluginIdValue; x?: number; y?: number; w?: number; h?: number; rotation_deg?: number; content?: string; title?: string; subtitle?: string; color?: string; url?: string; shape_kind?: ShapeKindName | string; items?: Array<{ content: string; completed?: boolean }>; columns?: string[]; rows?: string[][]; locked?: boolean; layer_id?: PluginIdValue; parent_id?: PluginIdValue | null; surface?: PluginSurfacePatch; text_style?: PluginTextStylePatch; plugin_state?: Record<string, unknown>; plugin_fallback?: PluginFallbackSummary; plugin_blob_refs?: string[] }
    | { kind: 'delete_elements'; element_ids: PluginIdValue[] }
    | { kind: 'set_selection'; element_ids: PluginIdValue[] }
    | { kind: 'connect_created'; from_index: number; to_index: number; label?: string; color?: string; line_style?: ConnectorLineStyle; arrow_end?: ConnectorArrowEnd }
    | { kind: 'connect_elements'; from_element_id: PluginIdValue; to_element_id: PluginIdValue; from_side?: AnchorSide; to_side?: AnchorSide; from_port?: string; to_port?: string; label?: string; color?: string; line_style?: ConnectorLineStyle; arrow_end?: ConnectorArrowEnd }
    | { kind: 'update_connector'; connector_id: PluginIdValue; from_element_id?: PluginIdValue; to_element_id?: PluginIdValue; label?: string | null }
    | { kind: 'delete_connector'; connector_id: PluginIdValue }
    | { kind: 'manage_layer'; op: PluginLayerOp };

  interface HudImeState { active: boolean; cursor_rect?: Rect; purpose?: 'normal' | 'code' | 'number' | 'password' | 'search'; surrounding_text?: string; selection_utf8?: [number, number]; }
  type ScenePatchOp =
    | { op: 'set_title'; title: string }
    | { op: 'set_pill_badge'; pill_badge: string | null; pill_badge_tone?: 'neutral' | 'accent' | 'success' | 'warning' | 'danger' | null }
    | { op: 'set_window_style'; window_style: HudWindowStyle | null }
    | { op: 'set_header_actions'; header_actions: HudHeaderAction[] }
    | { op: 'replace_layer'; layer: KernelLayer }
    | { op: 'insert_layer'; parent_id: number; index: number; layer: KernelLayer }
    | { op: 'remove_layer'; layer_id: number }
    | { op: 'set_layer_transform'; layer_id: number; transform: Affine2D | null }
    | { op: 'set_layer_style'; layer_id: number; style: LayerStyle }
    | { op: 'set_hit_regions'; layer_id: number; hit_regions: KernelHitRegion[] }
    | { op: 'set_viewport_scroll'; layer_id: number; offset: Vec2 }
    | { op: 'set_viewport_camera'; layer_id: number; offset: Vec2; zoom: number }
    | { op: 'upsert_floating_layer'; layer: HudFloatingLayer }
    | { op: 'remove_floating_layer'; layer_id: number }
    | { op: 'invalidate_draw_surface'; surface_id: number; revision: number }
    | ({ op: 'set_shader_uniforms' } & HudShaderUniformUpdate)
    | { op: 'set_text_selection'; layer_id: number; start: number; end: number }
    | { op: 'set_raw_text_value'; layer_id: number; value: string };
  interface HudScenePatch { panel_id: string; ops: ScenePatchOp[]; }

  type PluginHostRequest =
    | { op: 'read_selection'; req_id: number } | { op: 'read_board'; req_id: number }
    | { op: 'read_workspace'; req_id: number; query?: string; board_id?: string }
    | { op: 'commit_board_ops'; req_id: number; undo_label: string; ops: PluginBoardOp[] }
    | { op: 'kv_get'; req_id: number; key: string } | { op: 'kv_set'; req_id?: number; key: string; value: string; value_base64?: string }
    | { op: 'kv_delete'; req_id?: number; key: string } | { op: 'kv_list'; req_id: number; prefix?: string }
    | { op: 'http_stream_start'; stream_id: number; method: 'GET' | 'POST' | 'PUT' | 'PATCH' | 'DELETE' | 'HEAD'; url: string; headers: Array<[string, string]>; secret_slot?: string | null; body: string; body_base64?: string; binary_response?: boolean }
    | { op: 'http_stream_cancel'; stream_id: number } | { op: 'focus_element'; element_id: PluginIdValue }
    | { op: 'open_plugin_settings'; section?: 'general' | 'permissions' | 'secrets' }
    | { op: 'cloud_files_list'; req_id: number; path?: string } | { op: 'cloud_files_read'; req_id: number; path: string }
    | { op: 'cloud_files_write'; req_id: number; path: string; content: string; content_base64?: string; expected_etag?: string | null }
    | { op: 'cloud_files_mkdir'; req_id: number; path: string } | { op: 'cloud_files_rename'; req_id: number; from_path: string; to_path: string }
    | { op: 'cloud_files_trash'; req_id: number; path: string }
    | { op: 'cloud_files_resolve_conflict'; req_id: number; path: string; choice: 'keep_local' | 'keep_remote' }
    | { op: 'cloud_files_sync_now'; req_id: number }
    | { op: 'clipboard_read'; req_id: number } | { op: 'clipboard_write'; req_id: number; text: string }
    | { op: 'fs_pick_read_file'; req_id: number; title?: string; extensions?: string[]; binary?: boolean; multiple?: boolean }
    | { op: 'fs_pick_save_file'; req_id: number; suggested_name?: string; content: string; content_base64?: string }
    | { op: 'blob_store'; req_id: number; bytes_base64: string; mime_type: string } | { op: 'blob_read'; req_id: number; blob_ref: string }
    | { op: 'schedule_timer'; timer_id: number; delay_ms: number; repeat?: boolean } | { op: 'cancel_timer'; timer_id: number }
    | { op: 'send_plugin_message'; target_plugin_id: string; channel: string; payload: unknown }
    | { op: 'show_notice'; message: string; tone?: 'info' | 'success' | 'warning' | 'danger' }
    | { op: 'open_panel'; panel_id: string } | { op: 'close_panel'; panel_id?: string }
    | { op: 'resize_panel'; panel_id?: string; width?: number; height?: number }
    | { op: 'position_panel'; panel_id?: string; anchor: UiPanelAnchor }
    | { op: 'start_window_drag'; panel_id?: string } | { op: 'start_window_resize'; panel_id?: string; edge: ResizeEdge }
    | { op: 'measure_text_batch'; req_id: number; items: MeasureTextItem[] } | { op: 'pick_color'; req_id: number }
    | { op: 'request_repaint_after'; panel_id?: string; delay_ms: number } | { op: 'subscribe_frame_tick'; panel_id?: string; max_fps: number }
    | { op: 'play_audio'; voice_id: number; source: HudAudioSource; gain?: number; pan?: number; pitch?: number; looped?: boolean }
    | { op: 'set_audio_params'; voice_id: number; gain?: number; pan?: number; pitch?: number } | { op: 'stop_audio'; voice_id?: number }
    | { op: 'invalidate_hud_surface'; panel_id?: string; surface_id: number; filter?: TextureFilterMode }
    | { op: 'register_hud_shader'; panel_id?: string; spec: HudShaderRegisterSpec }
    | { op: 'unregister_hud_shader'; panel_id?: string; shader_id: number }
    | { op: 'set_shader_uniforms'; panel_id?: string; update: HudShaderUniformUpdate }
    | ({ op: 'set_ime_state'; panel_id?: string } & HudImeState)
    | { op: 'start_hud_drag'; panel_id?: string; payload: string; label: string; ghost_floating_layer_id?: number; allow_board_drop?: boolean }
    | { op: 'cancel_hud_drag' }
    | { op: 'set_text_selection'; panel_id?: string; layer_id: number; start: number; end: number };

  interface PluginPanelOutcome { hud_scene?: HudScene; scene_patch?: HudScenePatch; host_requests?: PluginHostRequest[]; }
  interface PluginToolOutcome {
    handled: boolean; clear_preview?: boolean; preview?: PluginToolPreviewShape[];
    cursor?: CursorKindName; deactivate_tool?: boolean; commit?: { undo_label: string; ops: PluginBoardOp[] };
    notice?: string; host_requests?: PluginHostRequest[];
  }
  interface BoardSelectionSummary {
    element_id: PluginIdValue; kind: string; title: string; text: string;
    x: number; y: number; w: number; h: number; plugin_id?: string; element_type?: string;
  }
  interface PluginExportElement {
    element_id: PluginIdValue; kind: string; title: string; text: string;
    x: number; y: number; w: number; h: number;
  }
  interface PluginExportConnector {
    connector_id: PluginIdValue; from_element_id: PluginIdValue; to_element_id: PluginIdValue; label?: string;
  }
  interface PluginActionRequest {
    action_id: string; surface: 'element_toolbar' | 'context_menu' | 'radial_menu' | 'command_palette';
    world_x: number; world_y: number; target_element_id?: PluginIdValue; selected_elements?: BoardSelectionSummary[];
  }
  interface PluginActionOutcome {
    handled: boolean; undo_label?: string; ops?: PluginBoardOp[]; open_panel_id?: string;
    focus_element_id?: PluginIdValue; notice?: string; host_requests?: PluginHostRequest[];
  }
  interface PluginImportRequest {
    importer_id: string; file_name: string; extension: string; mime_type?: string;
    content_utf8?: string; content_base64?: string; world_x: number; world_y: number;
  }
  interface PluginImportOutcome {
    handled: boolean; undo_label?: string; ops?: PluginBoardOp[]; notice?: string; error?: string;
  }
  interface PluginExportRequest {
    exporter_id: string; board_title: string; elements: PluginExportElement[];
    connectors?: PluginExportConnector[]; workspace_boards?: unknown[];
  }
  interface PluginExportOutcome {
    ok: boolean; filename?: string; mime_type?: string; content_utf8?: string; content_base64?: string; error?: string;
  }
  interface PluginUrlUnfurlRequest {
    unfurler_id: string; url: string; domain: string; world_x: number; world_y: number;
  }
  interface PluginUrlUnfurlOutcome {
    handled: boolean; undo_label?: string; ops?: PluginBoardOp[]; error?: string;
  }
  interface PluginMcpToolCallRequest {
    tool_id: string; args: Record<string, unknown>; board_title?: string; selected_elements?: BoardSelectionSummary[];
  }
  interface PluginMcpToolCallOutcome {
    ok: boolean; result_json?: unknown; error?: string; undo_label?: string; board_ops?: PluginBoardOp[];
    open_panel_id?: string; focus_element_id?: PluginIdValue; notice?: string; host_requests?: PluginHostRequest[];
  }

  function rgba(r: number, g: number, b: number, a?: number): ColorSpec;
  function themeColor(tokenId: number): ColorSpec;
  class DisplayListBuilder {
    imposter(rect: Rect, cornerRadius: number, borderWidth: number, borderStyle: number, hasShadow: boolean, fill: ColorSpec, border: ColorSpec, lodMinPx?: number): this;
    card(rect: Rect, cornerRadius: number, borderWidth: number, fill: ColorSpec, border: ColorSpec, hasShadow?: boolean, borderStyle?: number, lodMinPx?: number): this;
    shape(shapeId: number, rect: Rect, rotation: number, strokeWidth: number, fill: ColorSpec, stroke: ColorSpec, assetRef?: string | null, lodMinPx?: number): this;
    text(rect: Rect, fontSize: number, align: number, weight: number, color: ColorSpec, value: string, lodMinPx?: number, flags?: number): this;
    media(rect: Rect, assetRef: string, cornerRadius: number, maskKind?: number, opacity?: number, lodMinPx?: number): this;
    stroke(points: readonly (readonly [number, number])[], width: number, color: ColorSpec, lodMinPx?: number): this;
    surface(rect: Rect, kind: number, handle: PluginIdValue | bigint, lodMinPx?: number, radiusPx?: number): this;
    hitRegion(regionId: number, rect: Rect, cursor?: number, hoverAlpha?: number, tooltip?: string, flags?: number): this;
    finish(): Uint8Array;
  }
  class PixelSurfaceFrame {
    constructor(width: number, height: number, dirtyX?: number, dirtyY?: number, dirtyW?: number, dirtyH?: number, fullClear?: boolean);
    setPixel(x: number, y: number, r: number, g: number, b: number, a?: number): void;
    fillRect(x: number, y: number, w: number, h: number, r: number, g: number, b: number, a?: number): this;
    encode(): Uint8Array;
  }
  class SpsfEncoder extends PixelSurfaceFrame {}
  class ShdlBuilder {
    clippedMesh(clipRect: Rect, texture: KernelTextureRef, vertices: readonly ShdlVertex[] | ShdlVertexSoA, indices: readonly number[] | Uint32Array): this;
    vectorPath(spec: VectorPathSpec): this;
    batchQuads(texture: KernelTextureRef, quads: readonly ShdlBatchQuad[]): this;
    batchLines(lines: readonly ShdlBatchLine[]): this;
    shapedTextRun(spec: ShapedTextSpec): this;
    pushTransform(matrix: Affine2D): this; popTransform(): this;
    pushClipRect(rect: Rect): this; pushClipRounded(rect: Rect, radius: number): this; popClip(): this;
    finish(): Uint8Array;
  }
  class ShdlEncoder extends ShdlBuilder {}
  class CanvasGradient { addColorStop(offset: number, color: string | readonly [number, number, number, number?]): this; }
  class HudCanvas2D {
    width: number; height: number;
    fillStyle: string | readonly number[] | CanvasGradient; strokeStyle: string | readonly number[] | CanvasGradient;
    lineWidth: number; lineCap: 'butt' | 'round' | 'square'; lineJoin: 'miter' | 'round' | 'bevel';
    globalAlpha: number; font: string; textAlign: 'left' | 'center' | 'right';
    constructor(width?: number, height?: number, opts?: { fontMetrics?: { mono_advance_at_14?: number } });
    createLinearGradient(x0: number, y0: number, x1: number, y1: number): CanvasGradient;
    createRadialGradient(x0: number, y0: number, r0: number, x1: number, y1: number, r1: number): CanvasGradient;
    createConicGradient(startAngle: number, x: number, y: number): CanvasGradient;
    setLineDash(segments: readonly number[]): void; getLineDash(): number[];
    save(): void; restore(): void; translate(tx: number, ty: number): void; rotate(rad: number): void; scale(sx: number, sy?: number): void;
    transform(a: number, b: number, c: number, d: number, e: number, f: number): void;
    setTransform(a: number, b: number, c: number, d: number, e: number, f: number): void;
    resetTransform(): void; clipRect(x: number, y: number, w: number, h: number, radius?: number): void; clip(): void;
    beginPath(): void; closePath(): void; moveTo(x: number, y: number): void; lineTo(x: number, y: number): void;
    quadraticCurveTo(cpx: number, cpy: number, x: number, y: number): void;
    bezierCurveTo(cp1x: number, cp1y: number, cp2x: number, cp2y: number, x: number, y: number): void;
    arc(x: number, y: number, r: number, startAngle: number, endAngle: number): void;
    rect(x: number, y: number, w: number, h: number): void; roundRect(x: number, y: number, w: number, h: number, r: number): void;
    fill(fillRule?: 'nonzero' | 'evenodd'): void; stroke(): void;
    fillRect(x: number, y: number, w: number, h: number): void; strokeRect(x: number, y: number, w: number, h: number): void; clearRect(x: number, y: number, w: number, h: number): void;
    fillText(text: string, x: number, y: number, maxWidth?: number): void; measureText(text: string): { width: number };
    drawImage(texRef: KernelTextureRef, dx: number, dy: number, dw: number, dh: number, sx?: number, sy?: number, sw?: number, sh?: number): void;
    finish(): Uint8Array;
  }
  interface WidgetOutput { layer: KernelLayer; floating: HudFloatingLayer[]; shdl: Array<[number, Uint8Array]>; host_requests: PluginHostRequest[]; }
  interface Signal<T> { (): T; set(next: T | ((prev: T) => T)): void; subscribe(fn: (val: T) => void): () => void; }
  const Fragment: unique symbol;
  function h(tag: string | symbol | ((props: Record<string, unknown>) => unknown), props: Record<string, unknown> | null, ...children: unknown[]): KernelLayer | unknown[];
  function createSignal<T>(initial: T): Signal<T>;
  const UI: {
    defaultTheme(themeColors?: Partial<Record<UiThemeToken, Rgba8>>): Record<string, readonly number[]>;
    VirtualList(cfg: Record<string, unknown>): WidgetOutput; DataTable(cfg: Record<string, unknown>): WidgetOutput;
    SplitDock(cfg: Record<string, unknown>): WidgetOutput; Combobox(cfg: Record<string, unknown>): WidgetOutput;
    ContextMenu(cfg: Record<string, unknown>): WidgetOutput; MenuBar(cfg: Record<string, unknown>): WidgetOutput;
    RadialPieMenu(cfg: Record<string, unknown>): WidgetOutput; CodeEditor(cfg: Record<string, unknown>): WidgetOutput;
    NumberScrubber(cfg: Record<string, unknown>): WidgetOutput; ColorWheel(cfg: Record<string, unknown>): WidgetOutput;
    Modal(cfg: Record<string, unknown>): WidgetOutput;
  };
  const Kernel: {
    readonly Hud: typeof Hud; readonly ScenePatch: typeof ScenePatch; readonly ShdlBuilder: typeof ShdlBuilder;
    readonly ShdlEncoder: typeof ShdlEncoder; readonly SpsfEncoder: typeof SpsfEncoder; readonly ShdlTextFlags: typeof ShdlTextFlags;
    readonly CursorKind: typeof CursorKind; readonly encodeShfeFrame: typeof encodeShfeFrame; readonly HostReq: typeof HostReq;
  };
  function encodeShfeFrame(outcomeJson: PluginPanelOutcome, surfaces?: readonly (readonly [number, Uint8Array])[], spsfSurfaces?: readonly (readonly [number, Uint8Array])[]): Uint8Array;
  const Hud: Record<string, (...args: any[]) => any>;
  const ScenePatch: Record<string, (...args: any[]) => any>;
  const HostReq: Record<string, (...args: any[]) => PluginHostRequest>;
  const BoardOp: Record<string, (...args: any[]) => PluginBoardOp>;
}

interface SingularityPluginHandlers {
  renderElement?(elementId: number | string, state: Record<string, unknown>, width: number, height: number): Uint8Array;
  onElementEvent?(elementId: number | string, state: Record<string, unknown>, event: Record<string, unknown>): Record<string, unknown>;
  onPanelEvent?(panelId: string, event: Record<string, unknown>): SingularitySDK.PluginPanelOutcome | Uint8Array;
  onHudDrawListRender?(panelId: string, surfaceId: number, width: number, height: number, scale: number): Uint8Array;
  onHudSurfaceRender?(panelId: string, surfaceId: number, maxW: number, maxH: number): Uint8Array;
  onPortInput?(elementId: number | string, state: Record<string, unknown>, payload: Record<string, unknown>): Record<string, unknown>;
  onToolEvent?(toolId: string, event: Record<string, unknown>): SingularitySDK.PluginToolOutcome;
  onImportFile?(request: SingularitySDK.PluginImportRequest): SingularitySDK.PluginImportOutcome;
  onExportBoard?(request: SingularitySDK.PluginExportRequest): SingularitySDK.PluginExportOutcome;
  onUnfurlUrl?(request: SingularitySDK.PluginUrlUnfurlRequest): SingularitySDK.PluginUrlUnfurlOutcome;
  onMcpToolCall?(request: SingularitySDK.PluginMcpToolCallRequest): SingularitySDK.PluginMcpToolCallOutcome;
  onActionTriggered?(request: SingularitySDK.PluginActionRequest): SingularitySDK.PluginActionOutcome;
  onElementChanged?(event: Record<string, unknown>): Record<string, unknown>;
  onSelectionChanged?(event: Record<string, unknown>): Record<string, unknown>;
  onConnectorChanged?(event: Record<string, unknown>): Record<string, unknown>;
  onHostEvent?(event: Record<string, unknown>): Record<string, unknown>;
  onStateMigrate?(elementId: number | string, fromVersion: number, toVersion: number, state: Record<string, unknown>): Record<string, unknown>;
  renderPixelSurface?(elementId: number | string, handle: number | string, state: Record<string, unknown>, maxW: number, maxH: number): Uint8Array;
  shaderSpec?(elementId: number | string, handle: number | string, state: Record<string, unknown>): Record<string, unknown>;
}
declare function definePlugin(handlers: SingularityPluginHandlers): SingularityPluginHandlers;
