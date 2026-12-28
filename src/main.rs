#[derive(Debug, thiserror::Error)]
pub enum MainError {
	#[error("Could not connect to session bus: {0}")]
	BusConnect(zbus::Error),

	#[error("Could not setup Portal monitor: {0}")]
	MonitorSetup(back_limit::ipc::portal::monitor::MonitorSetupError),
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), MainError> {
	let bus = zbus::connection::Builder::session()
		.build()
		.await
		.map_err(MainError::BusConnect)
		?;

	let app_info_rx = back_limit::ipc::portal::monitor::run_monitor(&bus)
		.await
		.map_err(MainError::MonitorSetup)
		?;



	unimplemented!()
}
