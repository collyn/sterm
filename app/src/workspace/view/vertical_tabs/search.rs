//! Filtering rows by the search query.

use super::*;

pub(super) fn pane_matches_query(
    props: &PaneProps<'_>,
    query_lower: &str,
    app: &AppContext,
) -> bool {
    search_fragments_contain_query(&props.rendered_search_text_fragments(app), query_lower)
}

pub(super) fn search_fragments_contain_query(fragments: &[String], query_lower: &str) -> bool {
    fragments
        .iter()
        .filter(|fragment| !fragment.trim().is_empty())
        .any(|fragment| fragment.to_lowercase().contains(query_lower))
}

pub(super) fn pane_search_text_fragments(
    custom_title: Option<&str>,
    generated_fragments: Vec<String>,
) -> Vec<String> {
    let mut fragments = Vec::new();
    let mut seen = HashMap::new();
    if let Some(custom_title) = custom_title {
        push_normalized_unique_summary_text(&mut fragments, &mut seen, custom_title);
    }
    for fragment in generated_fragments {
        push_normalized_unique_summary_text(&mut fragments, &mut seen, &fragment);
    }
    fragments
}

pub(super) fn non_terminal_search_text_fragments(title: &str, subtitle: &str) -> Vec<String> {
    let mut fragments = vec![title.to_string()];
    if !subtitle.trim().is_empty() {
        fragments.push(subtitle.to_string());
    }
    fragments
}

pub(super) fn terminal_pane_search_text_fragments(
    terminal_pane: &TerminalPane,
    display_title_override: Option<&str>,
    app: &AppContext,
) -> Vec<String> {
    let terminal_view = terminal_pane.terminal_view(app);
    let terminal_view = terminal_view.as_ref(app);
    let title_text = terminal_view.terminal_title_from_shell();
    let working_directory = terminal_view
        .display_working_directory(app)
        .filter(|wd| !wd.trim().is_empty())
        .unwrap_or_else(|| title_text.clone());
    let agent_text = terminal_agent_text(terminal_view, app);
    let (conversation_display_title, cli_agent_title) =
        preferred_agent_tab_titles(&agent_text, agent_tab_text_preference(app));

    let primary_text = display_title_override
        .map(str::to_owned)
        .unwrap_or_else(|| {
            terminal_primary_line_data(
                terminal_view.is_long_running_and_user_controlled(),
                conversation_display_title,
                cli_agent_title,
                title_text.as_str(),
                working_directory.as_str(),
                terminal_title_fallback_font(&agent_text),
                terminal_view.last_completed_command_text(),
            )
            .text()
            .to_string()
        });
    let pull_request_label = terminal_view
        .current_pull_request_url(app)
        .as_deref()
        .map(terminal_pull_request_badge_label);

    terminal_search_text_fragments(
        primary_text,
        working_directory,
        terminal_view.current_git_branch(app),
        terminal_kind_badge_label(agent_text.is_oz_agent, agent_text.cli_agent),
        pull_request_label,
        terminal_view.current_diff_line_changes(app),
    )
}

pub(super) fn terminal_search_text_fragments(
    primary_text: String,
    working_directory: String,
    git_branch: Option<String>,
    kind_badge_label: String,
    pull_request_label: Option<String>,
    diff_stats: Option<GitLineChanges>,
) -> Vec<String> {
    let mut fragments = vec![primary_text, working_directory, kind_badge_label];
    if let Some(git_branch) = git_branch.filter(|branch| !branch.trim().is_empty()) {
        fragments.push(git_branch);
    }
    if let Some(pull_request_label) = pull_request_label.filter(|label| !label.trim().is_empty()) {
        fragments.push(pull_request_label);
    }
    if let Some(diff_stats) = diff_stats {
        fragments.push(vtab_diff_stats_text(&diff_stats));
    }
    fragments
}
