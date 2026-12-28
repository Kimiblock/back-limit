/**
	Run a Portal backend monitor for application cassification
*/
pub async fn run_monitor(
	dbus:	zbus::Connection,
) -> Result<tokio::sync::mpsc::Receiver<super::AppInfo>, MonitorSetupError> {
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
				println!("$BACK_LIMIT_PORTAL_BACKEND not set, defaulting to gnome");
				name.push_str(
					"gnome"
				);
				name
			}
		};
	};

	unimplemented!()
}

#[derive(thiserror::Error, Debug)]
pub enum MonitorSetupError {}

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
