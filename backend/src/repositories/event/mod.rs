//! Repository functions for the singleton `event_settings` table.

pub mod find_event_settings;
pub mod find_event_settings_for_update;
pub mod insert_event_settings;
pub mod lock_event_settings;
pub mod update_event_settings;

pub use find_event_settings::find_event_settings;
pub use find_event_settings_for_update::find_event_settings_for_update;
pub use insert_event_settings::insert_event_settings;
pub use lock_event_settings::lock_event_settings;
pub use update_event_settings::update_event_settings;
