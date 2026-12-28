mod gnome;

/**
	Run a Portal backend monitor for application cassification
*/
pub async fn run_monitor(
	dbus:	&zbus::Connection,
) -> Result<tokio::sync::mpsc::Receiver<Vec<super::AppInfo>>, MonitorSetupError> {
	let service_name = {
		let mut name = String::from("org.freedesktop.impl.portal.desktop.");

		match std::env::var("BACK_LIMIT_PORTAL_BACKEND") {
			Ok(v)	=> {
				name.push_str(
					v.as_ref()
				);
				name
			}
			Err(_)	=> {
				eprintln!("$BACK_LIMIT_PORTAL_BACKEND not set, defaulting to gnome");
				name.push_str(
					"gnome"
				);
				name
			}
		}
	};

	let (tx, rx) = tokio::sync::mpsc::channel(1);

	match service_name.as_str() {
		"org.freedesktop.impl.portal.desktop.gnome"
			=>
		{
			let proxy = gnome::GnomeShellIntrospectProxy::new(dbus)
				.await
				.map_err(MonitorSetupError::Proxy)
				?;

			let changed_stream = proxy
				.receive_state_changed()
				.await
				.expect("Could not receive state changed signal");

			tokio::spawn(
				monitor(
					changed_stream,
					dbus.clone(),
					service_name,
					tx,
				)
			);
		}
		_	=> {
			let proxy = BackgroundProxy::new(dbus, service_name.clone())
				.await
				.map_err(MonitorSetupError::Proxy)
				?;

			let changed_stream = proxy
				.receive_state_changed()
				.await
				.expect("Could not receive state changed signal");

			tokio::spawn(
				monitor(
					changed_stream,
					dbus.clone(),
					service_name,
					tx,
				)
			);
		}
	};

	Ok(rx)
}

/**
	Actual monitor loop
*/
async fn monitor(
	mut stream:	impl futures_util::StreamExt + Unpin,
	bus:		zbus::Connection,
	service:	String,
	tx:		tokio::sync::mpsc::Sender<Vec<super::AppInfo>>,
) {
	// use futures_util::StreamExt;

	let proxy = BackgroundProxy::new(&bus, service)
		.await
		.expect("Could not create background proxy");

	#[cfg(debug_assertions)]
	println!("Started Portal monitor");

	while let Some(_) = stream.next().await {
		#[cfg(debug_assertions)]
		println!("Running applications changed");

		let app_info_raw = proxy
			.get_states()
			.await
			.expect("Could not get app states");

		let info = super::AppInfo::from_raw_bus(app_info_raw);

		#[cfg(debug_assertions)]
		println!("Deserialised application states: {info:#?}");

		tx
			.send(info)
			.await
			.expect("Could not send application states")
	}
}

#[derive(thiserror::Error, Debug)]
pub enum MonitorSetupError {
	#[error("Could not connect to Portal backend: {0}")]
	Proxy(zbus::Error),
}

#[zbus::proxy(
	interface	= "org.freedesktop.impl.portal.Background",
	default_path	= "/org/freedesktop/portal/desktop",
)]
trait Background {
	#[zbus(
		signal,
		name	= "RunningApplicationsChanged",
	)]
	async fn state_changed(&self) -> Result<(), zbus::Error>;

	#[zbus(
		name	= "GetAppState",
	)]
	async fn get_states(&self) -> Result<std::collections::HashMap<String, zbus::OwnedVariant>, zbus::Error>;
}
