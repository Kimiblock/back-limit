/**
	GNOME specific monitor
*/
pub async fn run_gnome_monitor(
	bus:	zbus::Connection,
	tx:	tokio::sync::mpsc::Sender<Vec<super::super::AppInfo>>,
) {
	let shell_proxy = GnomeShellIntrospectProxy::new(&bus)
		.await
		.expect("Could not connect to GNOME Shell");


	let monitor_conn = zbus::Connection::session()
		.await
		.expect("Could not create Monitor connection");

	let monitor_proxy = zbus::fdo::MonitoringProxy::new(&monitor_conn)
		.await
		.expect("Could not connect to org.freedesktop.DBus");

	monitor_proxy
		.become_monitor(
			&[
				zbus::MatchRule::builder()
					.msg_type(zbus::message::Type::MethodCall)
					.path("/org/gnome/Shell/Introspect")
					.interface("org.gnome.Shell.Introspect")
					.member("GetRunningApplications")
					.build()
					.expect("Could not build match rule"),
				zbus::MatchRule::builder()
					.msg_type(zbus::message::Type::MethodReturn)
					.build()
					.expect("Could not build match rule"),
				// Don't capture errors
				// zbus::MatchRule::builder()
				//	.msg_type(zbus::message::Type::Error)
				//	.build()
				//	.expect("Could not build match rule"),
			],
			// Not used, must be 0
			0,
		)
		.await
		.expect("Could not become monitor");

	let mut changed_stream = shell_proxy
		.receive_state_changed()
		.await
		.expect("Could not listen for Shell Introspection");

	use futures_util::StreamExt;
	use super::super::AppInfo;

	while let Some(v) = changed_stream.next().await {
		#[cfg(debug_assertions)]
		println!("Received change from GNOME Shell");

		let mut infos = vec![];

		let running_apps: RunningApplications = v
			.message()
			.body()
			.deserialize()
			.expect("Could not deserialise running applications");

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
				false	=> {super::super::State::Background}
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
