/**
	Implements .get() for Systemd
*/
mod get;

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
}
