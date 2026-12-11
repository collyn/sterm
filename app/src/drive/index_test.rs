use warpui::{
    platform::WindowStyle, App, SingletonEntity, ViewHandle,
};

use crate::{cloud_object::{model::persistence::ObjectStoreModel, Owner, StoredObjectSyncStatus}, drive::ObjectTypeAndId, menu::MenuItem, notebooks::{NotebookObject, NotebookObjectModel}, server::ids::{ClientId, SyncId}, workflows::{workflow::Workflow, WorkflowObject, WorkflowObjectModel}};

use super::{DriveIndex, DriveIndexAction};

fn create_index(app: &mut App) -> ViewHandle<DriveIndex> {
    let (_, index) = app.add_window(WindowStyle::NotStealFocus, DriveIndex::new);
    index
}

fn create_workflow(app: &mut App) -> SyncId {
    ObjectStoreModel::handle(app).update(app, |object_store_model, ctx| {
        let client_id = ClientId::new();
        let sync_id = SyncId::ClientId(client_id);
        let workflow = Workflow::new("my workflow", "my command");
        object_store_model.create_object(
            sync_id,
            WorkflowObject::new_local(
                WorkflowObjectModel::new(workflow),
                Owner::mock_current_user(),
                None,
                client_id,
            ),
            ctx,
        );
        sync_id
    })
}

fn create_notebook(app: &mut App) -> SyncId {
    ObjectStoreModel::handle(app).update(app, |object_store_model, ctx| {
        let client_id = ClientId::new();
        let sync_id = SyncId::ClientId(client_id);
        object_store_model.create_object(
            sync_id,
            NotebookObject::new_local(
                NotebookObjectModel::default(),
                Owner::mock_current_user(),
                None,
                client_id,
            ),
            ctx,
        );
        sync_id
    })
}

fn set_object_in_error(app: &mut App, object_type_and_id: &ObjectTypeAndId) {
    ObjectStoreModel::handle(app).update(
        app,
        |object_store_model, _ctx: &mut warpui::ModelContext<'_, ObjectStoreModel>| {
            if let Some(object) = object_store_model.get_mut_by_uid(&object_type_and_id.uid()) {
                object.set_pending_content_changes_status(StoredObjectSyncStatus::Errored);
            }
        },
    );
}

fn label_for_menu_item(item: &MenuItem<DriveIndexAction>) -> &str {
    if let MenuItem::Item(item) = item {
        item.label()
    } else {
        panic!("item provided wasn't of type MenuItem::Item")
    }
}
