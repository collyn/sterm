use chrono::Utc;
use lazy_static::lazy_static;
use settings::{RespectUserSyncSetting, SyncToCloud};
use warpui::{App, ModelHandle};

use crate::auth::AuthManager;
use crate::auth::AuthStateProvider;
use crate::auth::UserUid;
use crate::auth::TEST_USER_UID;
use crate::cloud_object::model::actions::ObjectActions;
use crate::cloud_object::model::generic_string_model::GenericStringModel;
use crate::cloud_object::model::view::EditorState;
use crate::cloud_object::model::view::ObjectStoreViewModel;
use crate::cloud_object::model::view::UpdateTimestamp;
use crate::cloud_object::model::view::EDITOR_TIMEOUT_DURATION_MINUTES;
use crate::cloud_object::Owner;
use crate::cloud_object::StoredObjectMetadata;
use crate::cloud_object::StoredObjectPermissions;
use crate::cloud_object::StoredObjectStatuses;
use crate::cloud_object::StoredObjectSyncStatus;
use crate::drive::folders::FolderObjectModel;
use crate::drive::DriveIndexVariant;
use crate::features::FeatureFlag;
use crate::notebooks::NotebookObjectModel;
use crate::server::ids::ClientId;
use crate::server::ids::ServerId;
use crate::settings::init_and_register_user_preferences;
use crate::settings::Preference;
use crate::system::SystemStats;
use crate::workspaces::team::Team;
use crate::workspaces::user_profiles::UserProfiles;
use crate::workspaces::user_workspaces::UserWorkspaces;
use crate::workspaces::workspace::Workspace;

use crate::workspaces::workspace::WorkspaceUid;
use crate::NetworkStatus;
use crate::UpdateManager;

use super::*;

fn create_object_store_model(
    app: &mut App,
    objects: Vec<Box<dyn StoredObject>>,
) -> ModelHandle<ObjectStoreModel> {
    // Make sure to register the ObjectStoreModel singleton - some StoredObject methods
    // find it and other dependencies via the AppContext.
    app.add_singleton_model(|_ctx| ObjectStoreModel::new(None, objects, None))
}

lazy_static! {
    /// Mock the user being on _a_ team in tests, so that the team drive is available.
    /// Otherwise, any team objects will appear shared.
    static ref TEST_TEAM: Team = Team::from_local_cache(
        ServerId::from(1),
        "Test Team".to_string(),
        None,
        None,
        None,
    );

    static ref TEST_WORKSPACE: Workspace = Workspace::from_local_cache(
        WorkspaceUid::from(ServerId::from(1)),
        "Test Workspace".to_string(),
        Some(vec![TEST_TEAM.clone()]),
    );
}

fn initialize_app(app: &mut App, cached_objects: Vec<Box<dyn StoredObject>>) {
    // Add the necessary singleton models to the App
    app.add_singleton_model(|_| NetworkStatus::new());
    app.add_singleton_model(|_| SystemStats::new());
    app.add_singleton_model(|_| AuthStateProvider::new_for_test());
    app.add_singleton_model(AuthManager::new_for_test);
    app.add_singleton_model(|ctx| UserWorkspaces::mock(vec![TEST_WORKSPACE.clone()], ctx));
    app.add_singleton_model(|_ctx| ObjectStoreModel::new(None, cached_objects, None));
    app.add_singleton_model(|ctx| UpdateManager::new(None, ctx));
    app.add_singleton_model(|_| UserProfiles::new(Vec::new()));
    app.add_singleton_model(ObjectStoreViewModel::new);
    app.add_singleton_model(|_| ObjectActions::new(Vec::new()));
}

fn mock_stored_metadata() -> StoredObjectMetadata {
    let mut metadata = StoredObjectMetadata::mock();
    metadata.revision = Some(Revision::now());
    metadata.metadata_last_updated_ts = Some(Utc::now().into());
    metadata
}

fn mock_permissions() -> StoredObjectPermissions {
    StoredObjectPermissions {
        owner: Owner::mock_current_user(),
        guests: Vec::new(),
        permissions_last_updated_ts: None,
        anyone_with_link: None,
    }
}

fn mock_cloud_folder(id: SyncId, name: String, folder_id: Option<SyncId>) -> FolderObject {
    FolderObject::new(
        id,
        FolderObjectModel {
            name,
            is_open: true,
            is_warp_pack: false,
        },
        StoredObjectMetadata {
            pending_changes_statuses: StoredObjectStatuses {
                content_sync_status: StoredObjectSyncStatus::NoLocalChanges,
                has_pending_metadata_change: false,
                has_pending_permissions_change: false,
                pending_untrash: false,
                pending_delete: false,
            },
            folder_id,
            revision: Default::default(),
            metadata_last_updated_ts: Default::default(),
            current_editor_uid: Default::default(),
            trashed_ts: Default::default(),
            is_welcome_object: false,
            creator_uid: None,
            last_editor_uid: None,
            last_task_run_ts: None,
        },
        mock_permissions(),
    )
}

fn mock_trashed_cloud_folder(id: SyncId, name: String, folder_id: Option<SyncId>) -> FolderObject {
    let mut folder = mock_cloud_folder(id, name, folder_id);
    folder.metadata.trashed_ts = Some(ServerTimestamp::from_unix_timestamp_micros(10).unwrap());
    folder
}

fn folder_from_object_store_model(model: &ObjectStoreModel, id: SyncId) -> &FolderObject {
    model.get_folder_by_uid(&id.uid()).expect("is a folder")
}

/// Mock receiving an RTC update. These tests update objects by mocking RTC messages so that they
/// don't need to mock the server API for updates. The unit tests for [`UpdateManager`] ensure that
/// updates from both RTC and client actions emit the same events.
// Zap(本地化,Phase 2d-4a-1):RTC 入口 `received_message_from_server` 随 `Listener`
// 一并物理删除,以下依赖 `receive_rtc_update` / `move_object` helper 的 4 个
// folder 排序时间戳测试(test_update_folder_timestamp_from_*)与 helper 同一删除,
// 本地写入路径下的 metadata 更新由 `ObjectStoreModel` 直接接手,无需 RTC 路径。

#[test]
fn test_create_json_object() {
    let client_id = ClientId::default();
    let id = SyncId::ClientId(client_id);
    let json_object: Box<dyn StoredObject> = Box::new(PreferenceObject::new(
        id,
        GenericStringModel::new(
            Preference::new(
                "test_storage_key".to_owned(),
                "{\"test_key\": \"test_value\"}",
                SyncToCloud::Globally(RespectUserSyncSetting::Yes),
            )
            .expect("error creating preference"),
        ),
        StoredObjectMetadata {
            pending_changes_statuses: StoredObjectStatuses {
                content_sync_status: StoredObjectSyncStatus::NoLocalChanges,
                has_pending_metadata_change: false,
                has_pending_permissions_change: false,
                pending_untrash: false,
                pending_delete: false,
            },
            folder_id: Default::default(),
            revision: Default::default(),
            metadata_last_updated_ts: Default::default(),
            current_editor_uid: Default::default(),
            trashed_ts: Default::default(),
            is_welcome_object: false,
            creator_uid: None,
            last_editor_uid: None,
            last_task_run_ts: None,
        },
        mock_permissions(),
    ));

    App::test((), |mut app| async move {
        let object_store_model = create_object_store_model(&mut app, vec![json_object]);
        object_store_model.read(&app, |model, _| {
            let json_object: &PreferenceObject =
                model.get_object_of_type(&id).expect("model should exist");
            assert_eq!(
                json_object.model().string_model.storage_key,
                "test_storage_key".to_owned()
            );
        });
    })
}

fn check_cloud_folders(app: &mut App, number_of_folders: usize) {
    ObjectStoreModel::handle(app).read(app, |model, _| {
        assert_eq!(
            number_of_folders,
            model.get_all_active_and_inactive_folders().count(),
            "we expected {} folders, and received {}",
            number_of_folders,
            model.get_all_active_and_inactive_folders().count()
        );
    });
}

fn check_cloud_workflows(app: &mut App, number_of_workflows: usize) {
    ObjectStoreModel::handle(app).read(app, |model, _| {
        assert_eq!(
            number_of_workflows,
            model.get_all_active_and_inactive_workflows().count(),
            "we expected {} workflows, and received {}",
            number_of_workflows,
            model.get_all_active_and_inactive_workflows().count()
        );
    });
}

fn check_cloud_notebooks(app: &mut App, number_of_notebooks: usize) {
    ObjectStoreModel::handle(app).read(app, |model, _| {
        assert_eq!(
            number_of_notebooks,
            model.get_all_active_and_inactive_notebooks().count(),
            "we expected {} notebooks, and received {}",
            number_of_notebooks,
            model.get_all_active_and_inactive_notebooks().count()
        );
    });
}

#[test]
fn test_collapse_all_in_location() {
    /*
       the folder structure looks like:

       test1
        ↳ test 4
         ↳ test 5
       test 2
        ↳ test 6
         ↳ test 7
       test 3

    */
    let folder_1_id: SyncId = SyncId::ServerId(1.into());
    let folder_2_id: SyncId = SyncId::ServerId(2.into());
    let folder_3_id: SyncId = SyncId::ServerId(3.into());
    let folder_4_id: SyncId = SyncId::ServerId(4.into());
    let folder_5_id: SyncId = SyncId::ServerId(5.into());
    let folder_6_id: SyncId = SyncId::ServerId(6.into());
    let folder_7_id: SyncId = SyncId::ServerId(7.into());

    let folders = vec![
        mock_cloud_folder(folder_1_id, "test1".to_string(), None),
        mock_cloud_folder(folder_2_id, "test2".to_string(), None),
        mock_cloud_folder(folder_3_id, "test3".to_string(), None),
        mock_cloud_folder(folder_4_id, "test4".to_string(), Some(folder_1_id)),
        mock_cloud_folder(folder_5_id, "test5".to_string(), Some(folder_4_id)),
        mock_cloud_folder(folder_6_id, "test6".to_string(), Some(folder_2_id)),
        mock_cloud_folder(folder_7_id, "test7".to_string(), Some(folder_6_id)),
    ]
    .into_iter()
    .map(|o| Box::new(o) as Box<dyn StoredObject>)
    .collect();

    App::test((), |mut app| async move {
        app.add_singleton_model(UserWorkspaces::default_mock);
        let object_store_model = create_object_store_model(&mut app, folders);

        object_store_model.update(&mut app, |model, ctx| {
            // first, collapse all folders in folder 1
            model.collapse_all_in_location(
                StoredObjectLocation::Folder(folder_1_id),
                DriveIndexVariant::MainIndex,
                ctx,
            );

            // folders 1, 4, and 5 should be collapsed
            let folder_1 = folder_from_object_store_model(model, folder_1_id);
            let folder_4 = folder_from_object_store_model(model, folder_4_id);
            let folder_5 = folder_from_object_store_model(model, folder_5_id);
            assert!(!folder_1.model.is_open);
            assert!(!folder_4.model.is_open);
            assert!(!folder_5.model.is_open);
            // but the others are still open
            let folder_2 = folder_from_object_store_model(model, folder_2_id);
            let folder_3 = folder_from_object_store_model(model, folder_3_id);
            let folder_6 = folder_from_object_store_model(model, folder_6_id);
            let folder_7 = folder_from_object_store_model(model, folder_7_id);
            assert!(folder_2.model.is_open);
            assert!(folder_3.model.is_open);
            assert!(folder_6.model.is_open);
            assert!(folder_7.model.is_open);

            model.collapse_all_in_location(
                StoredObjectLocation::Space(Default::default()),
                DriveIndexVariant::MainIndex,
                ctx,
            );
            // now all folders in this space are collapsed
            let folder_1 = folder_from_object_store_model(model, folder_1_id);
            let folder_2 = folder_from_object_store_model(model, folder_2_id);
            let folder_3 = folder_from_object_store_model(model, folder_3_id);
            let folder_4 = folder_from_object_store_model(model, folder_4_id);
            let folder_5 = folder_from_object_store_model(model, folder_5_id);
            let folder_6 = folder_from_object_store_model(model, folder_6_id);
            let folder_7 = folder_from_object_store_model(model, folder_7_id);
            assert!(!folder_1.model.is_open);
            assert!(!folder_2.model.is_open);
            assert!(!folder_3.model.is_open);
            assert!(!folder_4.model.is_open);
            assert!(!folder_5.model.is_open);
            assert!(!folder_6.model.is_open);
            assert!(!folder_7.model.is_open);
        });
    })
}

#[test]
fn test_collapse_all_in_trash() {
    /*
       the folder structure looks like:

       test1 -- trashed by user
        ↳ test 4
         ↳ test 5 -- trashed by user
       test 2 -- trashed by user
        ↳ test 6
         ↳ test 7
       test 3 -- trashed by user

       the structure in the trash index looks like:

       test1 -- trashed by user
        ↳ test 4
       test 5 -- trashed by user
       test 2 -- trashed by user
        ↳ test 6
         ↳ test 7
       test 3 -- trashed by user

    */
    let folder_1_id: SyncId = SyncId::ServerId(1.into());
    let folder_2_id: SyncId = SyncId::ServerId(2.into());
    let folder_3_id: SyncId = SyncId::ServerId(3.into());
    let folder_4_id: SyncId = SyncId::ServerId(4.into());
    let folder_5_id: SyncId = SyncId::ServerId(5.into());
    let folder_6_id: SyncId = SyncId::ServerId(6.into());
    let folder_7_id: SyncId = SyncId::ServerId(7.into());

    let folders = vec![
        mock_trashed_cloud_folder(folder_1_id, "test1".to_string(), None),
        mock_trashed_cloud_folder(folder_2_id, "test2".to_string(), None),
        mock_trashed_cloud_folder(folder_3_id, "test3".to_string(), None),
        mock_cloud_folder(folder_4_id, "test4".to_string(), Some(folder_1_id)),
        mock_trashed_cloud_folder(folder_5_id, "test5".to_string(), Some(folder_4_id)),
        mock_cloud_folder(folder_6_id, "test6".to_string(), Some(folder_2_id)),
        mock_cloud_folder(folder_7_id, "test7".to_string(), Some(folder_6_id)),
    ]
    .into_iter()
    .map(|o| Box::new(o) as Box<dyn StoredObject>)
    .collect();

    App::test((), |mut app| async move {
        app.add_singleton_model(UserWorkspaces::default_mock);
        let object_store_model = create_object_store_model(&mut app, folders);

        object_store_model.update(&mut app, |model, ctx| {
            // first, collapse all folders in folder 1
            model.collapse_all_in_location(
                StoredObjectLocation::Folder(folder_1_id),
                DriveIndexVariant::Trash,
                ctx,
            );

            // folders 1, 4 should be collapsed
            let folder_1 = folder_from_object_store_model(model, folder_1_id);
            let folder_4 = folder_from_object_store_model(model, folder_4_id);
            assert!(!folder_1.model.is_open);
            assert!(!folder_4.model.is_open);
            // but the others, including folder 5, are still open
            let folder_2 = folder_from_object_store_model(model, folder_2_id);
            let folder_3 = folder_from_object_store_model(model, folder_3_id);
            let folder_5 = folder_from_object_store_model(model, folder_5_id);
            let folder_6 = folder_from_object_store_model(model, folder_6_id);
            let folder_7 = folder_from_object_store_model(model, folder_7_id);
            assert!(folder_2.model.is_open);
            assert!(folder_3.model.is_open);
            assert!(folder_5.model.is_open);
            assert!(folder_6.model.is_open);
            assert!(folder_7.model.is_open);

            model.collapse_all_in_location(
                StoredObjectLocation::Space(Default::default()),
                DriveIndexVariant::Trash,
                ctx,
            );
            // now all folders in this space are collapsed
            let folder_1 = folder_from_object_store_model(model, folder_1_id);
            let folder_2 = folder_from_object_store_model(model, folder_2_id);
            let folder_3 = folder_from_object_store_model(model, folder_3_id);
            let folder_4 = folder_from_object_store_model(model, folder_4_id);
            let folder_5 = folder_from_object_store_model(model, folder_5_id);
            let folder_6 = folder_from_object_store_model(model, folder_6_id);
            let folder_7 = folder_from_object_store_model(model, folder_7_id);
            assert!(!folder_1.model.is_open);
            assert!(!folder_2.model.is_open);
            assert!(!folder_3.model.is_open);
            assert!(!folder_4.model.is_open);
            assert!(!folder_5.model.is_open);
            assert!(!folder_6.model.is_open);
            assert!(!folder_7.model.is_open);
        });
    })
}

#[test]
fn test_breadcrumbs() {
    let folder_1_id: SyncId = SyncId::ServerId(1.into());
    let folder_2_id: SyncId = SyncId::ServerId(2.into());
    let folder_3_id: SyncId = SyncId::ServerId(3.into());

    let folders = vec![
        mock_cloud_folder(folder_1_id, "test1".to_string(), None),
        mock_cloud_folder(folder_2_id, "test2".to_string(), Some(folder_1_id)),
        mock_cloud_folder(folder_3_id, "test3".to_string(), Some(folder_2_id)),
    ]
    .into_iter()
    .map(|f| Box::new(f) as Box<dyn StoredObject>)
    .collect::<Vec<_>>();

    App::test((), |mut app| async move {
        initialize_app(&mut app, folders.clone());

        ObjectStoreModel::handle(&app).read(&app, |_, ctx| {
            assert_eq!("Personal".to_string(), folders[0].breadcrumbs(ctx));
            assert_eq!("Personal / test1".to_string(), folders[1].breadcrumbs(ctx));
            assert_eq!(
                "Personal / test1 / test2".to_string(),
                folders[2].breadcrumbs(ctx)
            );
        });
    });
}

/// Asserts that the object with the given ID has the expected sorting timestamp.
#[track_caller]
fn assert_sorting_timestamp(id: ServerId, expected_ts: impl Into<ServerTimestamp>, app: &App) {
    let sorting_timestamp = app.read(|ctx| {
        let object = ObjectStoreModel::as_ref(ctx).get_by_uid(&id.uid())?;
        ObjectStoreViewModel::as_ref(ctx).object_sorting_timestamp(
            object,
            UpdateTimestamp::Revision,
            ctx,
        )
    });
    assert_eq!(
        sorting_timestamp,
        Some(expected_ts.into()),
        "Unexpected timestamp for {}",
        id.uid()
    );
}

/// Helper: compute active UIDs using the naive (non-memoized) is_trashed approach.
fn naive_active_object_uids(model: &ObjectStoreModel) -> HashSet<String> {
    model
        .as_cloud_objects()
        .filter(|obj| !obj.is_trashed(model))
        .map(|obj| obj.uid())
        .collect()
}

#[test]
fn active_object_uids_matches_naive_with_empty_model() {
    App::test((), |mut app| async move {
        let object_store_model = create_object_store_model(&mut app, vec![]);
        object_store_model.read(&app, |model, _| {
            let active = model.active_object_uids();
            assert_eq!(active, naive_active_object_uids(model));
            assert!(active.is_empty());
        });
    });
}
