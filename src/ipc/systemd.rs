pub mod proxies;

/**
	Maps application IDs to systemd service names
*/
pub mod mapper;

/**
	Implements .get() for Systemd
*/
mod get;

/**
	Implements .list_units for Systemd
*/
mod list_units;

/**
	A handle that can implement various methods to influence systemd.

	Get with .get() trait.
*/
pub struct Systemd {
	connection:	zlink::Connection<zlink::tokio::unix::Stream>,
}

#[derive(thiserror::Error, Debug)]
pub enum SystemdError {
	#[error("Could not lookup runtime directory: {0}")]
	RuntimeDirectory(xdg::BaseDirectoriesError),

	#[error("Could not connect to io.systemd.Manager socket: {0}")]
	ConnectSocket(zlink::Error),

	#[error("Could not communicate with Manager Varlink API: {0}")]
	ZlinkError(zlink::Error),
}
