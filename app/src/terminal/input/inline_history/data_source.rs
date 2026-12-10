//! Data source for the inline history menu, providing both conversations and commands.
//!
//! Ordering semantics match the legacy up-arrow history menu:
//! - Items from different sessions appear before items from the current session
//! - Within each group, items are sorted by timestamp (oldest first)
//! - Commands are deduplicated, keeping the most recent occurrence
//! - The result is that current session items appear at the bottom (closer to input)

use crate::input_suggestions::{HistoryInputSuggestion, HistoryOrder};
use crate::search::data_source::{Query, QueryFilter, QueryResult};
use crate::search::mixer::DataSourceRunErrorWrapper;
use crate::search::SyncDataSource;
use crate::terminal::history::UpArrowHistoryConfig;
use crate::terminal::history::{History, LinkedWorkflowData};
use crate::terminal::input::inline_history::search_item::InlineHistoryItem;
use crate::terminal::input::inline_menu::{
    InlineMenuAction, InlineMenuClickBehavior, InlineMenuType,
};
use crate::terminal::model::session::active_session::ActiveSession;
use chrono::{DateTime, Local};
use ordered_float::OrderedFloat;
use warpui::{AppContext, Entity, EntityId, ModelHandle, SingletonEntity};

#[derive(Clone, Debug)]
pub enum AcceptHistoryItem {
    Command {
        command: String,
        linked_workflow_data: Option<LinkedWorkflowData>,
    },
}

impl AcceptHistoryItem {
    pub fn buffer_replacement_text(&self) -> Option<&String> {
        match self {
            AcceptHistoryItem::Command { command, .. } => Some(command),
        }
    }
}

impl InlineMenuAction for AcceptHistoryItem {
    const MENU_TYPE: InlineMenuType = InlineMenuType::InlineHistoryMenu;

    fn click_behavior(&self) -> InlineMenuClickBehavior {
        match self {
            AcceptHistoryItem::Command { .. } => InlineMenuClickBehavior::SelectOnClick,
        }
    }
}

/// Data source that provides command history for the inline history menu.
pub struct InlineHistoryMenuDataSource {
    terminal_view_id: EntityId,
    active_session: ModelHandle<ActiveSession>,
}

impl InlineHistoryMenuDataSource {
    pub fn new(terminal_view_id: EntityId, active_session: ModelHandle<ActiveSession>) -> Self {
        Self {
            terminal_view_id,
            active_session,
        }
    }
}

#[derive(Clone)]
struct MenuEntry {
    order: HistoryOrder,
    sort_timestamp: DateTime<Local>,
    command: String,
    linked_workflow_data: Option<LinkedWorkflowData>,
    display_timestamp: DateTime<Local>,
    prefix_match_len: usize,
}

impl SyncDataSource for InlineHistoryMenuDataSource {
    type Action = AcceptHistoryItem;

    fn run_query(
        &self,
        query: &Query,
        app: &AppContext,
    ) -> Result<Vec<QueryResult<Self::Action>>, DataSourceRunErrorWrapper> {
        let trimmed_query = query.text.trim();
        let prefix_match_len = trimmed_query.len();

        let session_id = self.active_session.as_ref(app).session(app).map(|s| s.id());

        let include_commands =
            query.filters.is_empty() || query.filters.contains(&QueryFilter::Commands);

        let history = History::handle(app).as_ref(app);
        let all_live_session_ids = history.all_live_session_ids();

        let entries = if include_commands {
            history
                .up_arrow_suggestions_for_terminal_view(
                    self.terminal_view_id,
                    session_id,
                    UpArrowHistoryConfig {
                        include_commands: true,
                    },
                    app,
                )
                .into_iter()
                .filter_map(|suggestion| {
                    let HistoryInputSuggestion::Command { entry } = &suggestion else {
                        return None;
                    };

                    let command = entry.command.trim();
                    if command.is_empty() {
                        return None;
                    }
                    if !trimmed_query.is_empty() && !command.starts_with(trimmed_query) {
                        return None;
                    }

                    Some(MenuEntry {
                        order: suggestion.history_order(session_id, &all_live_session_ids),
                        sort_timestamp: entry.start_ts.unwrap_or_default(),
                        command: command.to_string(),
                        linked_workflow_data: entry.linked_workflow_data(),
                        display_timestamp: entry.start_ts.unwrap_or_else(Local::now),
                        prefix_match_len,
                    })
                })
                .collect::<Vec<_>>()
        } else {
            Vec::new()
        };

        let mut results: Vec<QueryResult<AcceptHistoryItem>> = Vec::new();
        for entry in entries {
            let score = OrderedFloat(results.len() as f64);
            let search_item = InlineHistoryItem::command(
                entry.command,
                entry.linked_workflow_data,
                entry.display_timestamp,
            )
            .with_prefix_match_len(entry.prefix_match_len);

            results.push(QueryResult::from(search_item.with_score(score)));
        }

        Ok(results)
    }
}

impl Entity for InlineHistoryMenuDataSource {
    type Event = ();
}
