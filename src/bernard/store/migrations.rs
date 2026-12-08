pub(super) const VERSION: i64 = 2;
pub(super) const APPLICATION_ID: i64 = 0x41535043; // ASPC
pub(super) const REGISTRATION: &str = include_str!("migrations/0001_registration.sql");
pub(super) const APPROVALS: &str = include_str!("migrations/0002_approvals.sql");
