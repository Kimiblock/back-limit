#[derive(Debug, thiserror::Error)]
pub enum MainError {
	#[error("Could not connect to session bus: {0}")]
	BusConnect(zbus::Error),

	#[error("Could not connect to systemd: {0}")]
	SdBus(zbus::Error),

	#[error("Could not map application state with unit: {0}")]
	Map(back_limit::ipc::systemd::mapper::MapError),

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

	let systemd_proxy = back_limit::ipc::systemd::proxies::Manager1Proxy::new(&bus)
		.await
		.map_err(MainError::SdBus)
		?;

	let mut app_info_rx = back_limit::ipc::portal::monitor::run_monitor(&bus)
		.await
		.map_err(MainError::MonitorSetup)
		?;

	while let Some(v) = app_info_rx.recv().await {
		let unit_info = back_limit::ipc::systemd::list::list(
			&systemd_proxy,
			&bus,
		)
			.await
			.map_err(MainError::SdBus)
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

		for (app_info, unit_states) in mapped_info {
			if app_info.app_id == "com.steampowered" {
				continue;
			};

			for unit in unit_states {
				app_info
					.state
					.write_uclamp_max(unit.cgroup_path)
					.await;
			};
		};
	};

	Ok(())
}
