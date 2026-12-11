use std::sync::mpsc;

use warpui::{
    platform::WindowStyle, App, EntityId, ModelHandle, ViewContext, ViewHandle,
};

use crate::{notebooks::notebook::NotebookView, pane_group::NotebookPane, persistence::ModelEvent};

use super::NotebookManager;

struct TestState {
    manager: ModelHandle<NotebookManager>,
    model_events: mpsc::Receiver<ModelEvent>,
}

impl TestState {
    /// Add a notebook view, configured by `init`, and register it with the [`NotebookManager`].
    fn add_notebook<F>(&self, app: &mut App, init: F) -> ViewHandle<NotebookView>
    where
        F: FnOnce(&mut NotebookView, &mut ViewContext<NotebookView>),
    {
        let (window, notebook) = app.add_window(WindowStyle::NotStealFocus, |ctx| {
            let mut view = NotebookView::new(ctx);
            init(&mut view, ctx);
            view
        });

        self.manager.update(app, |manager, ctx| {
            let pane = NotebookPane::new(notebook.clone(), ctx);
            manager.register_pane(&pane, EntityId::new(), window, ctx)
        });

        notebook
    }

    /// All model events not yet received.
    fn model_events(&self) -> Vec<ModelEvent> {
        let mut events = Vec::new();
        while let Ok(event) = self.model_events.try_recv() {
            events.push(event);
        }
        events
    }
}
