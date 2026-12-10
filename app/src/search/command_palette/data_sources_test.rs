use chrono::Utc;
use settings::manager::SettingsManager;
use warpui::{App, SingletonEntity};

use super::*;
use crate::auth::AuthStateProvider;
use crate::cloud_object::{Owner, StoredObjectMetadata, StoredObjectPermissions};
use crate::notebooks::manager::NotebookManager;
use crate::notebooks::{NotebookObject, NotebookObjectModel};
use crate::server::ids::SyncId::{self};
use crate::settings::AISettings;
use crate::workflows::workflow::Workflow;
use crate::workflows::{WorkflowObject, WorkflowObjectModel};
use crate::{
    cloud_object::update_manager::UpdateManager,
    cloud_object::{
        model::{persistence::ObjectStoreModel, view::ObjectStoreViewModel},
        Revision,
    },
    network::NetworkStatus,
    notebooks::NotebookId,
    search::data_source::Query,
    system::SystemStats,
    workflows::WorkflowId,
    workspaces::{user_profiles::UserProfiles, user_workspaces::UserWorkspaces},
};

fn mock_metadata() -> StoredObjectMetadata {
    let mut metadata = StoredObjectMetadata::mock();
    metadata.revision = Some(Revision::now());
    metadata
}

fn mock_permissions(owner: Owner) -> StoredObjectPermissions {
    StoredObjectPermissions {
        owner,
        guests: Vec::new(),
        permissions_last_updated_ts: Some(Utc::now().into()),
        anyone_with_link: None,
    }
}

fn mock_workflow(id: WorkflowId, owner: Owner) -> WorkflowObject {
    let sync_id = SyncId::ServerId(id.into());
    WorkflowObject::new(
        sync_id,
        WorkflowObjectModel::new(Workflow::new(format!("foo{id}"), format!("bar{id}"))),
        mock_metadata(),
        mock_permissions(owner),
    )
}

fn initialize_app(app: &mut App) {
    // Add the necessary singleton models to the App
    app.add_singleton_model(|_| NetworkStatus::new());
    app.add_singleton_model(|_| SystemStats::new());
    app.add_singleton_model(|ctx| UserWorkspaces::mock(vec![], ctx));
    app.add_singleton_model(ObjectStoreModel::mock);
    app.add_singleton_model(|ctx| UpdateManager::new(None, ctx));
    app.add_singleton_model(|_| UserProfiles::new(Vec::new()));
    app.add_singleton_model(ObjectStoreViewModel::new);
    app.add_singleton_model(NotebookManager::mock);
    app.add_singleton_model(|_| SettingsManager::default());
    app.add_singleton_model(|_| AuthStateProvider::new_for_test());
    app.update(crate::settings::init_and_register_user_preferences);
    app.update(AISettings::register_and_subscribe_to_events);
}
