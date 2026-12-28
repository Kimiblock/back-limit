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
