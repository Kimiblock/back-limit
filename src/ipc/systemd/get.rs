impl super::Systemd {
	pub async fn get(xdg: xdg::BaseDirectories) -> Result<Self, super::SystemdError> {
		/*
			@ runtime_dir/systemd/io.systemd.Manager
		*/
		let socket_path = {
			let mut path = xdg
				.get_runtime_directory()
				.map_err(super::SystemdError::RuntimeDirectory)
				?
				.to_path_buf();

			path.push("systemd");

			path.push("io.systemd.Manager");

			path
		};

		let conn = zlink::tokio::unix::connect(&socket_path)
			.await
			.map_err(super::SystemdError::ConnectSocket)
			?;

		Ok(
			Self {
				connection:	conn,
			}
		)
	}
}
