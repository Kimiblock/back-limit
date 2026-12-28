#[derive(Debug, thiserror::Error)]
pub enum MainError {
	#[error("Could not connect to session bus: {0}")]
	BusConnect(zbus::Error),

	#[error("Could not connect to systemd: {0}")]
	SdConnect(back_limit::ipc::systemd::SystemdError),

	#[error("Could not retrieve unit status: {0}")]
	ListUnit(back_limit::ipc::systemd::SystemdError),

	#[error("Could not map application state with unit: {0}")]
	Map(back_limit::ipc::systemd::mapper::MapError),

	#[error("Could not setup Portal monitor: {0}")]
	MonitorSetup(back_limit::ipc::portal::monitor::MonitorSetupError),
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), MainError> {
	let xdg = xdg::BaseDirectories::new();

	let bus = zbus::connection::Builder::session()
		.build()
		.await
		.map_err(MainError::BusConnect)
		?;

	let mut sd_conn = back_limit::ipc::systemd::Systemd::get(xdg)
		.await
		.map_err(MainError::SdConnect)
		?;

	let mut app_info_rx = back_limit::ipc::portal::monitor::run_monitor(&bus)
		.await
		.map_err(MainError::MonitorSetup)
		?;

	while let Some(v) = app_info_rx.recv().await {
		let unit_info = sd_conn
			.list_units()
			.await
			.map_err(MainError::ListUnit)
			?;

		let mapped_info = back_limit::ipc::systemd::mapper::map_app(
			unit_info,
			v,
		)
			.await
			.map_err(MainError::Map)
			?;

		#[cfg(debug_assertions)]
		println!("Mapped data: {mapped_info:#?}");
	}

	unimplemented!()
}
