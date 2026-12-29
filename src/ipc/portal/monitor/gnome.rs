/**
	GNOME specific monitor
*/
pub async fn run_gnome_monitor(
	tx:	tokio::sync::mpsc::Sender<Vec<super::super::AppInfo>>,
	bus:	zbus::Connection,
) {
	let monitor_conn = zbus::Connection::session()
		.await
		.expect("Could not create Monitor connection");

	let background_apps_proxy = BackgroundMonitorProxy::new(&bus)
		.await
		.expect("Could not create background apps proxy");

	let monitor_proxy = zbus::fdo::MonitoringProxy::new(&monitor_conn)
		.await
		.expect("Could not connect to org.freedesktop.DBus");

	monitor_proxy
		.become_monitor(
			&[
				zbus::MatchRule::builder()
					.msg_type(zbus::message::Type::MethodReturn)
					.sender("org.gnome.Shell.Introspect")
					.build()
					.expect("Could not build match rule"),
			],
			// Not used, must be 0
			0,
		)
		.await
		.expect("Could not become monitor");

	let mut changed_stream: zbus::MessageStream = monitor_conn.into();

	use futures_util::StreamExt;
	use super::super::AppInfo;

	while let Some(Ok(v)) = changed_stream.next().await {
		let body = v.body();


		#[cfg(debug_assertions)]
		println!("Received change from GNOME Shell");

		let mut infos = vec![];

		let running_apps: RunningApplications = match body.deserialize() {
			Ok(v)	=> v,
			Err(e)	=> {
				#[cfg(debug_assertions)]
				println!("Received a method_return that is likely not ours interest: {e}");
				continue;
			}
		};

		for app in running_apps {
			let mut extra_info = app.1;

			let variant = match extra_info.remove("sandboxed-app-id") {
				Some(v)	=> v,
				None	=> {
					#[cfg(debug_assertions)]
					println!("Skipping non-sandboxed application: {}", app.0);

					continue;
				}
			};

			let state = match extra_info.contains_key("active-on-seats") {
				true	=> {super::super::State::Active}
				false	=> {super::super::State::Foreground}
			};

			let app_id: String = variant
				.try_into()
				.expect("Could not deserialise String from sandboxed-app-id");

			infos.push(
				AppInfo {
					app_id,
					state,
				}
			);
		};

		let background_apps = background_apps_proxy
			.background_apps()
			.await
			.expect("Could not retrieve cached background apps");

		for mut app in background_apps {
			match app.remove("app_id") {
				Some(v)	=> {
					infos.push(
						AppInfo {
							state:	crate::ipc::portal::State::Background,
							app_id:	v
								.try_into()
								.expect("Could not deserialise app_id"),
						}
					);
				}
				None	=> {
					eprintln!("Missing app_id entry from background apps info")
				}
			};
		};

		tx.send(
			infos
		)
			.await
			.expect("Could not send AppInfo");
	};
}

/**
	a{sa{sv}}

	array of dictionary entries, which contains (application_desktop_file, HashMap<String, Variant>)

	The latter would contain a ("sandboxed-app-id", variant of string of application id)
*/
type RunningApplications = std::collections::HashMap<String, std::collections::HashMap<String, zbus::OwnedVariant>>;


#[zbus::proxy(
	interface	= "org.gnome.Shell.Introspect",
	default_service	= "org.gnome.Shell.Introspect",
	default_path	= "/org/gnome/Shell/Introspect",
)]
pub trait GnomeShellIntrospect {
	#[zbus(
		signal,
		name	= "RunningApplicationsChanged",
	)]
	async fn state_changed(&self) -> Result<(), zbus::Error>;
}

#[zbus::proxy(
	interface	= "org.freedesktop.background.Monitor",
	default_service	= "org.freedesktop.background.Monitor",
	default_path	= "/org/freedesktop/background/monitor",
)]
trait BackgroundMonitor {
	#[zbus(
		name	= "BackgroundApps",
		property(
			emits_changed_signal	= "true",
		),
	)]
	fn background_apps(&self) -> Result<BackgroundApps, zbus::Error>;
}

/**
	aa{sv}

	array of array of dictionary entries

	the latter part (array of dictionary entries) contains key information for the background app.

	Including app_id (string), instance (string), message (string).
*/
type BackgroundApps = Vec<std::collections::HashMap<String, zbus::OwnedVariant>>;
