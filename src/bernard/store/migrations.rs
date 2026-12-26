pub(super) const VERSION: i64 = 5;
pub(super) const CHECKPOINTS: &str = include_str!("migrations/0005_checkpoints.sql");
pub(super) const REPOSITORIES: &str = include_str!("migrations/0004_repositories.sql");
pub(super) const APPLICATION_ID: i64 = 0x41535043; // ASPC
pub(super) const REGISTRATION: &str = include_str!("migrations/0001_registration.sql");
pub(super) const APPROVALS: &str = include_str!("migrations/0002_approvals.sql");
pub(super) const CAPTURE: &str = include_str!("migrations/0003_capture.sql");
