use warp_core::ui::appearance::Appearance;
use warpui::{platform::WindowStyle, App};

use crate::{auth::{AuthManager, AuthStateProvider}, cloud_object::update_manager::UpdateManager, cloud_object::{model::{persistence::ObjectStoreModel, view::ObjectStoreViewModel}, Space}, drive::index::DriveIndexSection, network::NetworkStatus, settings_view::keybindings::KeybindingChangedNotifier, terminal::resizable_data::ResizableData, test_util::settings::initialize_settings_for_tests, workspaces::user_workspaces::UserWorkspaces, Assets, ObjectActions};

use super::DrivePanel;
