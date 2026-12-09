/// Marker type for the authenticated state of a type-state API.
#[derive(Clone, Copy)]
pub struct AuthenticatedState;

/// Marker type for the unauthenticated state of a type-state API.
#[derive(Clone, Copy)]
pub struct UnauthenticatedState;

/// Marker type for the initial state of a type-state API.
pub struct InitialState(pub !);
