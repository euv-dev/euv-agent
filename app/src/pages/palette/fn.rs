use super::*;

/// Returns `true` when every character of `needle` appears in order inside `haystack`.
///
/// # Arguments
///
/// - `&str` - Lowercased candidate string.
/// - `&str` - Lowercased query token.
///
/// # Returns
///
/// - `bool` - `true` when `needle` is an ordered subsequence of `haystack`.
fn palette_is_subsequence(haystack: &str, needle: &str) -> bool {
    let targets: Vec<char> = needle.chars().collect();
    if targets.is_empty() {
        return true;
    }
    let mut cursor: usize = 0;
    for ch in haystack.chars() {
        if ch == targets[cursor] {
            cursor += 1;
            if cursor == targets.len() {
                return true;
            }
        }
    }
    false
}

/// Computes the lexical match tier (`3` exact/prefix, `2` substring, `1` token/subsequence, `0` none) for a palette item.
///
/// # Arguments
///
/// - `&str` - Primary item title or trigger label.
/// - `&str` - Combined candidate text (title, description, metadata).
/// - `&str` - Trimmed, lowercased user query string.
///
/// # Returns
///
/// - `u8` - Lexical ranking tier in `0..=3`.
#[must_use]
fn palette_lexical_tier(title: &str, haystack: &str, query_lower: &str) -> u8 {
    if query_lower.is_empty() {
        return PAL_LEXICAL_TIER_EXACT;
    }
    let title_lower: String = title.to_lowercase();
    if title_lower == query_lower || title_lower.starts_with(query_lower) {
        return PAL_LEXICAL_TIER_EXACT;
    }
    let hay_lower: String = haystack.to_lowercase();
    if hay_lower.contains(query_lower) {
        return PAL_LEXICAL_TIER_SUBSTRING;
    }
    let mut has_token: bool = false;
    for token in query_lower.split_whitespace() {
        has_token = true;
        if !hay_lower.contains(token) && !palette_is_subsequence(&hay_lower, token) {
            return PAL_LEXICAL_TIER_NONE;
        }
    }
    if has_token {
        PAL_LEXICAL_TIER_SUBSEQUENCE
    } else {
        PAL_LEXICAL_TIER_NONE
    }
}

/// Checks whether a lowercased candidate haystack contains any meaningful bilingual expanded token.
///
/// # Arguments
///
/// - `&str` - Lowercased candidate haystack.
/// - `&[&str]` - Non-trivial whitespace tokens extracted from the expanded bilingual query.
///
/// # Returns
///
/// - `bool` - `true` when at least one expanded token matches `hay_lower`.
#[must_use]
fn palette_bilingual_token_hit(hay_lower: &str, expanded_tokens: &[&str]) -> bool {
    expanded_tokens
        .iter()
        .any(|token: &&str| hay_lower.contains(*token))
}

/// Evaluates fast case-insensitive fuzzy matching across lexical tiers with bilingual [`PaletteSparseMatcher`] natural-language fallback.
///
/// # Arguments
///
/// - `&str` - Candidate text combining item title, description, and category metadata.
/// - `&str` - Trimmed user query string.
///
/// # Returns
///
/// - `bool` - `true` when the candidate matches lexically or via bilingual sparse natural-language retrieval.
#[must_use]
pub(crate) fn palette_fuzzy_matches(haystack: &str, query: &str) -> bool {
    let trimmed: &str = query.trim();
    if trimmed.is_empty() {
        return true;
    }
    let query_lower: String = trimmed.to_lowercase();
    if palette_lexical_tier(haystack, haystack, &query_lower) > PAL_LEXICAL_TIER_NONE {
        return true;
    }
    let expanded: String = PaletteSparseMatcher::expand_bilingual_query(trimmed);
    let expanded_lower: String = expanded.to_lowercase();
    let expanded_tokens: Vec<&str> = expanded_lower
        .split_whitespace()
        .filter(|tok: &&str| tok.chars().count() >= PAL_BILINGUAL_TOKEN_MIN_CHARS)
        .collect();
    let hay_lower: String = haystack.to_lowercase();
    let token_aligned: bool = palette_bilingual_token_hit(&hay_lower, &expanded_tokens);
    let mut matcher: PaletteSparseMatcher = PaletteSparseMatcher::new();
    matcher.register(PAL_SINGLE_CANDIDATE_ID, haystack, haystack);
    let hits: Vec<SparseSearchHit> = matcher.match_query(trimmed, 1);
    let Some(top_hit) = hits.first() else {
        return false;
    };
    if top_hit.get_overlap() < PAL_SPARSE_MIN_OVERLAP {
        return false;
    }
    if token_aligned {
        top_hit.get_score_bps() >= PAL_SPARSE_MIN_SCORE_BPS
    } else {
        top_hit.get_score_bps() >= PAL_SPARSE_STRONG_SCORE_BPS
    }
}

/// Filters and ranks palette candidate `(title, haystack)` entries, keeping exact/substring/subsequence ASCII matches top-ranked and falling back to [`PaletteSparseMatcher`] for bilingual natural-language queries.
///
/// # Arguments
///
/// - `&str` - Raw user palette query string.
/// - `&[(String, String)]` - Ordered `(title, haystack)` candidate pairs.
///
/// # Returns
///
/// - `Vec<usize>` - Matched candidate indices ordered by descending lexical tier, descending sparse score, then original order.
#[must_use]
pub(crate) fn palette_rank_candidate_indices(
    query: &str,
    candidates: &[(String, String)],
) -> Vec<usize> {
    if candidates.is_empty() {
        return Vec::new();
    }
    let trimmed: &str = query.trim();
    if trimmed.is_empty() {
        return (0..candidates.len()).collect();
    }
    let query_lower: String = trimmed.to_lowercase();
    let mut matcher: PaletteSparseMatcher = PaletteSparseMatcher::new();
    let mut lexical_tiers: Vec<u8> = Vec::with_capacity(candidates.len());
    for (idx, (title, hay)) in candidates.iter().enumerate() {
        lexical_tiers.push(palette_lexical_tier(title, hay, &query_lower));
        let idx_key: String = idx.to_string();
        matcher.register(&idx_key, title, hay);
    }
    let sparse_hits: Vec<SparseSearchHit> = matcher.match_query(trimmed, candidates.len());
    let mut sparse_scores: Vec<(u16, u16)> = vec![(0, 0); candidates.len()];
    for hit in sparse_hits.iter() {
        if let Ok(idx) = hit.get_id().parse::<usize>()
            && let Some(slot) = sparse_scores.get_mut(idx)
        {
            *slot = (hit.get_overlap(), hit.get_score_bps());
        }
    }
    let expanded: String = PaletteSparseMatcher::expand_bilingual_query(trimmed);
    let expanded_lower: String = expanded.to_lowercase();
    let expanded_tokens: Vec<&str> = expanded_lower
        .split_whitespace()
        .filter(|tok: &&str| tok.chars().count() >= PAL_BILINGUAL_TOKEN_MIN_CHARS)
        .collect();
    let mut ranked: Vec<(u8, u16, usize)> = Vec::new();
    for (idx, (_, hay)) in candidates.iter().enumerate() {
        let tier: u8 = lexical_tiers[idx];
        let (overlap, score_bps): (u16, u16) = sparse_scores[idx];
        let sparse_matched: bool = if tier > PAL_LEXICAL_TIER_NONE {
            true
        } else if overlap >= PAL_SPARSE_MIN_OVERLAP && score_bps >= PAL_SPARSE_MIN_SCORE_BPS {
            let hay_lower: String = hay.to_lowercase();
            palette_bilingual_token_hit(&hay_lower, &expanded_tokens)
                || score_bps >= PAL_SPARSE_STRONG_SCORE_BPS
        } else {
            false
        };
        if sparse_matched {
            ranked.push((tier, score_bps, idx));
        }
    }
    ranked.sort_by(|a: &(u8, u16, usize), b: &(u8, u16, usize)| {
        b.0.cmp(&a.0)
            .then_with(|| b.1.cmp(&a.1))
            .then_with(|| a.2.cmp(&b.2))
    });
    ranked
        .into_iter()
        .map(|(_, _, idx): (u8, u16, usize)| idx)
        .collect()
}

/// Mounts a compact uppercase section heading separating grouped Command Palette results.
///
/// # Arguments
///
/// - `&str` - Uppercase section title text.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted section heading text node handle.
fn mount_palette_section_header(title: &str, tokens: ThemeTokens) -> NodeId {
    let pal: ThemePalette = tokens.get_palette();
    let hdr_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(10.5))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(pal.get_muted_foreground())
        Space::Padding(Edges::new(SPACE_XS, SPACE_SM, 2.0, SPACE_SM))
        Flex::Shrink(FlexFactor::None)
    };
    let label: String = title.to_string();
    view! {
        text {
            style: hdr_style
            { label }
        }
    }
}

/// Mounts a single ghost-hover Command Palette action row with theme-remapped glyph, title, muted description, and category pill.
///
/// # Arguments
///
/// - `AppIconGlyph` - Vector glyph identifying the item category or plugin view.
/// - `String` - Primary row label.
/// - `String` - Concise muted inline description.
/// - `String` - Compact trailing pill label.
/// - `EuvTone` - Semantic tone applied to the trailing pill badge.
/// - `ThemeTokens` - Active design tokens.
/// - `F` - Click callback invoked when the row is selected.
///
/// # Returns
///
/// - `NodeId` - Mounted interactive palette row handle.
fn mount_palette_row<F>(
    glyph: AppIconGlyph,
    title: String,
    subtitle: String,
    pill_label: String,
    pill_tone: EuvTone,
    tokens: ThemeTokens,
    on_click: F,
) -> NodeId
where
    F: Fn(&Event) + 'static,
{
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let base_fg: Color = pal.get_muted_foreground();
    let row_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Number(36.0))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::SpaceBetween)
        Space::Gap(Length::Number(SPACE_SM))
        Space::Padding(Edges::new(0.0, SPACE_SM, 0.0, SPACE_SM))
        Paint::Radius(Length::Number(geo.get_radius_sm()))
        Paint::Background(COLOR_TRANSPARENT)
        Interact::Cursor(CursorIcon::Pointer)
        Flex::Shrink(FlexFactor::None)
    };
    let left_group_style: Style = style! {
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_SM))
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
    };
    let icon_style: Style = style! {
        Width::Size(Length::Number(15.0))
        Height::Size(Length::Number(15.0))
        Flex::Shrink(FlexFactor::None)
        Interact::PointerEvents(PointerEvents::None)
    };
    let paint_icon = move |bounds: Rect, dl: &mut DisplayList| {
        let cur_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
        let fg: Color = UiThemeState::remap_color(base_fg, tokens, cur_tok);
        draw_app_icon_glyph(glyph, bounds, dl, fg);
    };
    let title_style: Style = style! {
        Text::Size(Length::Number(geo.get_font_body()))
        Text::Weight(FontWeight::Medium)
        Text::Color(pal.get_foreground())
        Flex::Shrink(FlexFactor::None)
    };
    let sub_style: Style = style! {
        Text::Size(Length::Number((geo.get_font_body() - 1.5).max(11.5)))
        Text::Color(pal.get_muted_foreground())
        Layout::Overflow(Overflow::Hidden)
        Text::Overflow(TextOverflow::Ellipsis)
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
    };
    let pill_node: NodeId = view! {
        EuvBadge {
            label: pill_label
            tone: pill_tone
            tokens: tokens
        }
    };
    let a11y_title: String = title.clone();
    let row_node: NodeId = view! {
        row {
            style: row_style
            role: A11yRole::Button
            a11y_label: a11y_title
            on_click: on_click
            row {
                style: left_group_style
                canvas {
                    style: icon_style
                    painter: paint_icon
                }
                text {
                    style: title_style
                    { title }
                }
                text {
                    style: sub_style
                    { subtitle }
                }
            }
            { pill_node }
        }
    };
    let hover_paint: PaintStyle = style! {
        Paint::Background(pal.get_accent())
        Paint::Radius(Length::Number(geo.get_radius_sm()))
    }
    .get_paint();
    let ctx: Context = Context::current();
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(node) = tree.get_node_mut(row_node) {
                let _: &mut SceneNode = node.set_hover_style(Some(hover_paint));
            }
        },
        (),
    );
    row_node
}

/// Mounts the unified `Cmd+K` Command Palette body with instant fuzzy filtering across enabled views, slash commands, optional plugin toggles, saved custom models, and quick workspace actions.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted Command Palette body node handle.
#[cfg(test)]
#[must_use]
pub(crate) fn mount_command_palette_body(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    view! {
        CommandPaletteBody {
            state: state.clone()
            tokens: tokens
        }
    }
}

/// Renders the unified command palette modal body backing [`CommandPaletteBody`].
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active theme tokens snapshot.
///
/// # Returns
///
/// - `NodeId` - Mounted root scene node handle.
#[must_use]
pub(crate) fn render_command_palette_body(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    let live_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let pal: ThemePalette = live_tok.get_palette();
    let geo: ThemeGeometry = live_tok.get_geometry();
    let query_sig: Signal<String> = state.get_command_palette_query();
    let search_icon_fg: Color = pal.get_muted_foreground();
    let search_icon_style: Style = style! {
        Width::Size(Length::Number(16.0))
        Height::Size(Length::Number(16.0))
        Flex::Shrink(FlexFactor::None)
        Interact::PointerEvents(PointerEvents::None)
    };
    let paint_search = move |bounds: Rect, dl: &mut DisplayList| {
        let cur_tok: ThemeTokens = UiThemeState::live_tokens_untracked(live_tok);
        let fg: Color = UiThemeState::remap_color(search_icon_fg, live_tok, cur_tok);
        draw_app_icon_glyph(AppIconGlyph::Search, bounds, dl, fg);
    };
    let pal_loc: AppLocale = state.active_locale_untracked();
    let search_input: NodeId = view! {
        EuvInput {
            value: query_sig
            placeholder: t(pal_loc, I18N_KEY_PALETTE_PLACEHOLDER).to_string()
            tokens: live_tok
        }
    };
    let input_wrap_style: Style = style! {
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Flex::Direction(FlexDirection::Column)
    };
    let esc_style: Style = style! {
        Width::Size(Length::FitContent)
        Text::Size(Length::Number(10.5))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(pal.get_muted_foreground())
        Paint::Background(pal.get_muted())
        Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
        Paint::Radius(Length::Number(geo.get_radius_sm()))
        Space::Padding(Edges::new(3.0, 6.0, 3.0, 6.0))
        Flex::Shrink(FlexFactor::None)
    };
    let search_row_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_SM))
        Flex::Shrink(FlexFactor::None)
    };
    let search_bar: NodeId = view! {
        row {
            style: search_row_style
            canvas {
                style: search_icon_style
                painter: paint_search
            }
            column {
                style: input_wrap_style
                { search_input }
            }
            text {
                style: esc_style
                { PAL_ESC_BADGE }
            }
        }
    };
    let top_divider: NodeId = view! {
        EuvDivider {
            tokens: live_tok
        }
    };
    let snaps_sig: Signal<Vec<PluginStatusSnapshot>> = state.get_plugin_snapshots();
    let store_sig: Signal<ModelConfigStore> = state.get_model_store();
    let mode_sig: Signal<ThemeMode> = state.get_theme().get_mode();
    let scheme_sig: Signal<DesignScheme> = state.get_theme().get_scheme();
    let match_count_sig: Signal<usize> = Signal::new(0);
    let st_items: AgentClientState = state.clone();
    let build_results = move || -> Vec<NodeId> {
        let _mode_track: ThemeMode = mode_sig.get();
        let _scheme_track: DesignScheme = scheme_sig.get();
        let cur_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
        let cp: ThemePalette = cur_tok.get_palette();
        let cg: ThemeGeometry = cur_tok.get_geometry();
        let raw_query: String = query_sig.get().trim().to_string();
        let snaps: Vec<PluginStatusSnapshot> = snaps_sig.get();
        let store: ModelConfigStore = store_sig.get();
        let pal_loc: AppLocale = st_items.active_locale_untracked();
        let mut view_specs: Vec<(PluginViewSpec, String)> = Vec::new();
        for snap in snaps.iter() {
            if !snap.get_enabled() {
                continue;
            }
            let pid: &str = snap.get_manifest().get_id().as_str();
            let plugin_name: String =
                localized_plugin_name(pal_loc, pid, snap.get_manifest().get_name());
            for view_spec in snap.get_manifest().get_views().iter() {
                if view_spec.get_show_in_sidebar()
                    || view_spec.get_slot() == PluginSlotKind::CenterView
                {
                    view_specs.push((view_spec.clone(), plugin_name.clone()));
                }
            }
        }
        view_specs.sort_by(
            |a: &(PluginViewSpec, String), b: &(PluginViewSpec, String)| {
                a.0.get_order()
                    .cmp(&b.0.get_order())
                    .then_with(|| a.0.get_id().cmp(b.0.get_id()))
            },
        );
        let view_candidates: Vec<(String, String)> = view_specs
            .iter()
            .map(|(view_spec, plugin_name): &(PluginViewSpec, String)| {
                let localized_vtitle: String =
                    localized_plugin_view_title(pal_loc, view_spec.get_id(), view_spec.get_title());
                let hay: String = format!(
                    "{} {} {} {}",
                    localized_vtitle,
                    view_spec.get_title(),
                    plugin_name,
                    view_spec.get_id()
                );
                (localized_vtitle, hay)
            })
            .collect();
        let ranked_view_indices: Vec<usize> =
            palette_rank_candidate_indices(&raw_query, &view_candidates);
        let mut view_rows: Vec<NodeId> = Vec::with_capacity(ranked_view_indices.len());
        for idx in ranked_view_indices.into_iter() {
            let (view_spec, plugin_name): &(PluginViewSpec, String) = &view_specs[idx];
            let localized_vtitle: String = view_candidates[idx].0.clone();
            let target_vid: String = view_spec.get_id().clone();
            let st_nav: AgentClientState = st_items.clone();
            let on_pick = move |_: &Event| {
                st_nav.select_plugin_view(&target_vid);
                st_nav.close_overlay(OverlayLayer::CommandPalette);
            };
            let glyph: AppIconGlyph = app_icon_glyph_for_key(view_spec.get_icon());
            view_rows.push(mount_palette_row(
                glyph,
                localized_vtitle,
                plugin_name.clone(),
                t(pal_loc, I18N_KEY_PALETTE_PILL_VIEW).to_string(),
                EuvTone::Primary,
                cur_tok,
                on_pick,
            ));
        }
        let mut cmd_entries: Vec<(String, String)> = Vec::new();
        let mut cmd_candidates: Vec<(String, String)> = Vec::new();
        for snap in snaps.iter() {
            if !snap.get_enabled() {
                continue;
            }
            let m: &PluginManifest = snap.get_manifest();
            for cmd in m.get_commands().iter() {
                let loc_desc: String = I18nLabels::slash_command_description(
                    pal_loc,
                    cmd.get_trigger(),
                    cmd.get_description(),
                );
                let hay: String = if loc_desc.as_str() == cmd.get_description().as_str() {
                    format!(
                        "{} {} {}",
                        cmd.get_usage(),
                        cmd.get_description(),
                        m.get_name()
                    )
                } else {
                    format!(
                        "{} {loc_desc} {} {}",
                        cmd.get_usage(),
                        cmd.get_description(),
                        m.get_name()
                    )
                };
                cmd_candidates.push((cmd.get_trigger().clone(), hay));
                cmd_entries.push((cmd.get_trigger().clone(), loc_desc));
            }
        }
        let ranked_cmd_indices: Vec<usize> =
            palette_rank_candidate_indices(&raw_query, &cmd_candidates);
        let mut cmd_rows: Vec<NodeId> = Vec::with_capacity(ranked_cmd_indices.len());
        for idx in ranked_cmd_indices.into_iter() {
            let (trigger_str, loc_desc): &(String, String) = &cmd_entries[idx];
            let run_trigger: String = trigger_str.clone();
            let st_cmd: AgentClientState = st_items.clone();
            let on_run = move |_: &Event| {
                st_cmd.close_overlay(OverlayLayer::CommandPalette);
                let in_chat: bool = st_cmd.get_active_plugin_view_id().get_untracked().as_str()
                    == VIEW_ID_CORE_CHAT;
                if in_chat || !st_cmd.dispatch_plugin_command_in_workbench(&run_trigger) {
                    st_cmd.submit_user_input(&run_trigger);
                }
            };
            cmd_rows.push(mount_palette_row(
                AppIconGlyph::Terminal,
                trigger_str.clone(),
                loc_desc.clone(),
                t(pal_loc, I18N_KEY_PALETTE_PILL_CMD).to_string(),
                EuvTone::Neutral,
                cur_tok,
                on_run,
            ));
        }
        let mut plugin_entries: Vec<(String, String, String, String, bool)> = Vec::new();
        let mut plugin_candidates: Vec<(String, String)> = Vec::new();
        for snap in snaps.iter() {
            if snap.get_locked() {
                continue;
            }
            let m: &PluginManifest = snap.get_manifest();
            let is_on: bool = snap.get_enabled();
            let verb: &str = if is_on {
                t(pal_loc, I18N_KEY_PLUGINS_BTN_DISABLE)
            } else {
                t(pal_loc, I18N_KEY_PLUGINS_BTN_ENABLE)
            };
            let loc_name: String = localized_plugin_name(pal_loc, m.get_id(), m.get_name());
            let loc_desc: String = localized_plugin_desc(pal_loc, m.get_id(), m.get_description());
            let row_title: String = format!("{verb} {loc_name}");
            let hay: String = format!(
                "{row_title} {} {} {} {}",
                m.get_name(),
                m.get_id(),
                loc_desc,
                PAL_SEC_PLUGINS
            );
            plugin_candidates.push((row_title.clone(), hay));
            plugin_entries.push((
                m.get_id().clone(),
                m.get_icon().clone(),
                row_title,
                loc_desc,
                is_on,
            ));
        }
        let ranked_plugin_indices: Vec<usize> =
            palette_rank_candidate_indices(&raw_query, &plugin_candidates);
        let mut plugin_rows: Vec<NodeId> = Vec::with_capacity(ranked_plugin_indices.len());
        for idx in ranked_plugin_indices.into_iter() {
            let (plugin_id, icon_key, row_title, loc_desc, is_on): &(
                String,
                String,
                String,
                String,
                bool,
            ) = &plugin_entries[idx];
            let tog_id: String = plugin_id.clone();
            let next_enabled: bool = !*is_on;
            let st_tog: AgentClientState = st_items.clone();
            let on_toggle = move |_: &Event| {
                let _: Result<(), PluginActionError> = st_tog.toggle_plugin(&tog_id, next_enabled);
            };
            let (pill_text, pill_tone): (&str, EuvTone) = if *is_on {
                (
                    t(pal_loc, I18N_KEY_PALETTE_PILL_PLUGIN_ON),
                    EuvTone::Success,
                )
            } else {
                (
                    t(pal_loc, I18N_KEY_PALETTE_PILL_PLUGIN_OFF),
                    EuvTone::Neutral,
                )
            };
            plugin_rows.push(mount_palette_row(
                app_icon_glyph_for_key(icon_key),
                row_title.clone(),
                loc_desc.clone(),
                pill_text.to_string(),
                pill_tone,
                cur_tok,
                on_toggle,
            ));
        }
        let active_model_id: &str = store.get_active_profile_id().as_str();
        let model_candidates: Vec<(String, String)> = store
            .get_profiles()
            .iter()
            .map(|profile: &ModelProviderProfile| {
                let hay: String = format!(
                    "{} {} {} {}",
                    profile.get_name(),
                    profile.get_model_id(),
                    profile.get_wire_api().display_label(),
                    PAL_SEC_MODELS
                );
                (profile.get_name().clone(), hay)
            })
            .collect();
        let ranked_model_indices: Vec<usize> =
            palette_rank_candidate_indices(&raw_query, &model_candidates);
        let mut model_rows: Vec<NodeId> = Vec::with_capacity(ranked_model_indices.len());
        for idx in ranked_model_indices.into_iter() {
            let profile: &ModelProviderProfile = &store.get_profiles()[idx];
            let pid: String = profile.get_id().clone();
            let is_active: bool = pid.as_str() == active_model_id;
            let st_mod: AgentClientState = st_items.clone();
            let on_select = move |_: &Event| {
                let _: bool = st_mod.select_model_profile(&pid);
                st_mod.close_overlay(OverlayLayer::CommandPalette);
            };
            let (pill_text, pill_tone): (&str, EuvTone) = if is_active {
                (t(pal_loc, I18N_KEY_MODELS_BADGE_ACTIVE), EuvTone::Success)
            } else {
                (t(pal_loc, I18N_KEY_ANALYTICS_HDR_MODEL), EuvTone::Neutral)
            };
            let sub: String = format!(
                "{} · {}",
                profile.get_model_id(),
                profile.get_wire_api().display_label()
            );
            model_rows.push(mount_palette_row(
                AppIconGlyph::Cpu,
                profile.get_name().clone(),
                sub,
                pill_text.to_string(),
                pill_tone,
                cur_tok,
                on_select,
            ));
        }
        let act_pill: &str = t(pal_loc, I18N_KEY_PALETTE_PILL_ACTION);
        let act_new_lbl: &str = t(pal_loc, I18N_KEY_PALETTE_ACT_NEW_THREAD);
        let act_new_desc: &str = t(pal_loc, I18N_KEY_PALETTE_ACT_NEW_THREAD_DESC);
        let hay_new: String =
            format!("{act_new_lbl} {act_new_desc} {PAL_ACT_NEW_THREAD} {PAL_ACT_NEW_THREAD_DESC}");
        let act_theme_lbl: &str = t(pal_loc, I18N_KEY_PALETTE_ACT_TOGGLE_THEME);
        let act_theme_desc: &str = t(pal_loc, I18N_KEY_PALETTE_ACT_TOGGLE_THEME_DESC);
        let hay_theme: String = format!(
            "{act_theme_lbl} {act_theme_desc} {PAL_ACT_TOGGLE_THEME} {PAL_ACT_TOGGLE_THEME_DESC}"
        );
        let act_models_lbl: &str = t(pal_loc, I18N_KEY_PALETTE_ACT_OPEN_MODELS);
        let act_models_desc: &str = t(pal_loc, I18N_KEY_PALETTE_ACT_OPEN_MODELS_DESC);
        let hay_models: String = format!(
            "{act_models_lbl} {act_models_desc} {PAL_ACT_OPEN_MODELS} {PAL_ACT_OPEN_MODELS_DESC}"
        );
        let act_settings_lbl: &str = t(pal_loc, I18N_KEY_PALETTE_ACT_OPEN_SETTINGS);
        let act_settings_desc: &str = t(pal_loc, I18N_KEY_PALETTE_ACT_OPEN_SETTINGS_DESC);
        let hay_settings: String = format!(
            "{act_settings_lbl} {act_settings_desc} {PAL_ACT_OPEN_SETTINGS} {PAL_ACT_OPEN_SETTINGS_DESC}"
        );
        let act_sample_lbl: &str = t(pal_loc, I18N_KEY_PALETTE_ACT_IMPORT_SAMPLE);
        let act_sample_desc: &str = t(pal_loc, I18N_KEY_PALETTE_ACT_IMPORT_SAMPLE_DESC);
        let hay_sample: String = format!(
            "{act_sample_lbl} {act_sample_desc} {PAL_ACT_IMPORT_SAMPLE} {PAL_ACT_IMPORT_SAMPLE_DESC}"
        );
        let action_candidates: Vec<(String, String)> = vec![
            (act_new_lbl.to_string(), hay_new),
            (act_theme_lbl.to_string(), hay_theme),
            (act_models_lbl.to_string(), hay_models),
            (act_settings_lbl.to_string(), hay_settings),
            (act_sample_lbl.to_string(), hay_sample),
        ];
        let ranked_action_indices: Vec<usize> =
            palette_rank_candidate_indices(&raw_query, &action_candidates);
        let mut action_rows: Vec<NodeId> = Vec::with_capacity(ranked_action_indices.len());
        for idx in ranked_action_indices.into_iter() {
            match idx {
                0 => {
                    let st_act: AgentClientState = st_items.clone();
                    let on_new = move |_: &Event| {
                        let _: String = st_act.create_new_thread();
                        st_act.close_overlay(OverlayLayer::CommandPalette);
                    };
                    action_rows.push(mount_palette_row(
                        AppIconGlyph::Plus,
                        act_new_lbl.to_string(),
                        act_new_desc.to_string(),
                        act_pill.to_string(),
                        EuvTone::Neutral,
                        cur_tok,
                        on_new,
                    ));
                }
                1 => {
                    let st_act: AgentClientState = st_items.clone();
                    let theme_glyph: AppIconGlyph = if mode_sig.get_untracked() == ThemeMode::Dark {
                        AppIconGlyph::Sun
                    } else {
                        AppIconGlyph::Moon
                    };
                    let on_theme = move |_: &Event| {
                        st_act.toggle_theme_mode();
                        st_act.close_overlay(OverlayLayer::CommandPalette);
                    };
                    action_rows.push(mount_palette_row(
                        theme_glyph,
                        act_theme_lbl.to_string(),
                        act_theme_desc.to_string(),
                        act_pill.to_string(),
                        EuvTone::Neutral,
                        cur_tok,
                        on_theme,
                    ));
                }
                2 => {
                    let st_act: AgentClientState = st_items.clone();
                    let on_models = move |_: &Event| {
                        st_act.close_overlay(OverlayLayer::CommandPalette);
                        st_act.open_models_settings();
                    };
                    action_rows.push(mount_palette_row(
                        AppIconGlyph::Cpu,
                        act_models_lbl.to_string(),
                        act_models_desc.to_string(),
                        act_pill.to_string(),
                        EuvTone::Neutral,
                        cur_tok,
                        on_models,
                    ));
                }
                3 => {
                    let st_act: AgentClientState = st_items.clone();
                    let on_settings = move |_: &Event| {
                        st_act.close_overlay(OverlayLayer::CommandPalette);
                        st_act.open_settings_tab(0);
                    };
                    action_rows.push(mount_palette_row(
                        AppIconGlyph::Gear,
                        act_settings_lbl.to_string(),
                        act_settings_desc.to_string(),
                        act_pill.to_string(),
                        EuvTone::Neutral,
                        cur_tok,
                        on_settings,
                    ));
                }
                4 => {
                    let st_act: AgentClientState = st_items.clone();
                    let on_sample = move |_: &Event| {
                        let _: Result<DynamicImportOutcome, PluginActionError> =
                            st_act.import_sample_plugin(SamplePluginKind::Command, true);
                        st_act.select_plugin_view(VIEW_ID_CORE_PLUGINS);
                        st_act.close_overlay(OverlayLayer::CommandPalette);
                    };
                    action_rows.push(mount_palette_row(
                        AppIconGlyph::Sparkles,
                        act_sample_lbl.to_string(),
                        act_sample_desc.to_string(),
                        act_pill.to_string(),
                        EuvTone::Primary,
                        cur_tok,
                        on_sample,
                    ));
                }
                _ => {}
            }
        }
        let total_matches: usize = view_rows.len()
            + cmd_rows.len()
            + plugin_rows.len()
            + model_rows.len()
            + action_rows.len();
        let _: bool = match_count_sig.set_if_changed(total_matches);
        if total_matches == 0 {
            let empty_title_style: Style = style! {
                Text::Size(Length::Number(cg.get_font_body()))
                Text::Weight(FontWeight::Medium)
                Text::Color(cp.get_foreground())
            };
            let empty_sub_style: Style = style! {
                Text::Size(Length::Number((cg.get_font_body() - 1.5).max(11.5)))
                Text::Color(cp.get_muted_foreground())
            };
            let empty_box_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Column)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(SPACE_XS))
                Space::Padding(Edges::new(SPACE_LG, SPACE_MD, SPACE_LG, SPACE_MD))
                Paint::Background(cp.get_muted())
                Paint::Radius(Length::Number(cg.get_radius_md()))
            };
            let pal_empty_lbl: &str = t(pal_loc, I18N_KEY_PALETTE_EMPTY);
            let pal_empty_sub: &str = t(pal_loc, I18N_KEY_PALETTE_EMPTY_SUB);
            let empty_node: NodeId = view! {
                column {
                    style: empty_box_style
                    text {
                        style: empty_title_style
                        { pal_empty_lbl }
                    }
                    text {
                        style: empty_sub_style
                        { pal_empty_sub }
                    }
                }
            };
            return vec![empty_node];
        }
        let mut sections: Vec<NodeId> = Vec::with_capacity(total_matches + 5);
        if !view_rows.is_empty() {
            sections.push(mount_palette_section_header(
                t(pal_loc, I18N_KEY_PALETTE_SEC_VIEWS),
                cur_tok,
            ));
            sections.extend(view_rows);
        }
        if !cmd_rows.is_empty() {
            sections.push(mount_palette_section_header(
                t(pal_loc, I18N_KEY_PALETTE_SEC_COMMANDS),
                cur_tok,
            ));
            sections.extend(cmd_rows);
        }
        if !plugin_rows.is_empty() {
            sections.push(mount_palette_section_header(
                t(pal_loc, I18N_KEY_PALETTE_SEC_PLUGINS),
                cur_tok,
            ));
            sections.extend(plugin_rows);
        }
        if !model_rows.is_empty() {
            sections.push(mount_palette_section_header(
                t(pal_loc, I18N_KEY_PALETTE_SEC_MODELS),
                cur_tok,
            ));
            sections.extend(model_rows);
        }
        if !action_rows.is_empty() {
            sections.push(mount_palette_section_header(
                t(pal_loc, I18N_KEY_PALETTE_SEC_ACTIONS),
                cur_tok,
            ));
            sections.extend(action_rows);
        }
        sections
    };
    let list_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(2.0))
        Flex::Shrink(FlexFactor::None)
    };
    let build_footer = move || -> Vec<NodeId> {
        let _mode_track: ThemeMode = mode_sig.get();
        let _scheme_track: DesignScheme = scheme_sig.get();
        let cur_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
        let cp: ThemePalette = cur_tok.get_palette();
        let count: usize = match_count_sig.get();
        let hint_style: Style = style! {
            Text::Size(Length::Number(11.0))
            Text::Color(cp.get_muted_foreground())
            Layout::Overflow(Overflow::Hidden)
            Text::Overflow(TextOverflow::Ellipsis)
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
        };
        let count_str: String = count.to_string();
        let count_text: String = t_replace(
            pal_loc,
            I18N_KEY_PALETTE_RESULTS_COUNT,
            &[(I18N_PH_COUNT, count_str.as_str())],
        );
        let count_badge: NodeId = view! {
            EuvBadge {
                label: count_text
                tone: EuvTone::Neutral
                tokens: cur_tok
            }
        };
        let hint_lbl: &str = t(pal_loc, I18N_KEY_PALETTE_HINT_KEYS);
        let hint_node: NodeId = view! {
            text {
                style: hint_style
                { hint_lbl }
            }
        };
        vec![hint_node, count_badge]
    };
    let footer_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::SpaceBetween)
        Space::Gap(Length::Number(SPACE_SM))
        Space::Padding(Edges::new(6.0, SPACE_SM, 6.0, SPACE_SM))
        Paint::Background(pal.get_muted())
        Paint::Radius(Length::Number(geo.get_radius_sm()))
        Flex::Shrink(FlexFactor::None)
    };
    let wrap_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_SM))
        Flex::Shrink(FlexFactor::None)
    };
    view! {
        column {
            style: wrap_style
            { search_bar }
            { top_divider }
            column {
                style: list_style
                bind_children: build_results
            }
            row {
                style: footer_style
                bind_children: build_footer
            }
        }
    }
}
