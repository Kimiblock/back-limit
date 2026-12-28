#[zbus::proxy(
	interface	= "org.freedesktop.systemd1.Service",
	default_service	= "org.freedesktop.systemd1",
)]
pub trait Service1 {
	/**
		Get the unprefixed control group path
	*/
	#[zbus(
		name	= "ControlGroup",
		property(
			emits_changed_signal	= "const",
		),
	)]
	fn get_cgroup_path(&self) -> Result<String, zbus::Error>;
}

#[zbus::proxy(
	interface	= "org.freedesktop.systemd1.Scope",
	default_service	= "org.freedesktop.systemd1",
)]
pub trait Scope1 {
	/**
		Get the unprefixed control group path
	*/
	#[zbus(
		name	= "ControlGroup",
		property(
			emits_changed_signal	= "const",
		),
	)]
	fn get_cgroup_path(&self) -> Result<String, zbus::Error>;
}

#[zbus::proxy(
	interface	= "org.freedesktop.systemd1.Manager",
	default_service	= "org.freedesktop.systemd1",
	default_path	= "/org/freedesktop/systemd1",
)]
pub trait Manager1 {
	/**
		https://www.freedesktop.org/software/systemd/man/latest/org.freedesktop.systemd1.html#:~:text=ListUnits%28%29%20returns%20an%20array
	*/
	#[zbus(
		name	= "ListUnitsByPatterns",
	)]
	async fn list_units_by_patterns(
		&self,
		states:		Vec<&str>,
		patterns:	Vec<&str>,
	) -> Result<
		Vec<
			(
				// primary unit name
				String,
				// human-readable description string
				String,
				// load state
				String,
				// active state
				String,
				// sub state
				String,
				// unit that is being followed in its state by this unit
				String,
				// object path
				zbus::OwnedObjectPath,
				// queued job ID
				u32,
				// job type
				String,
				// job object path
				zbus::OwnedObjectPath,
			)
		>,
		zbus::Error,
	>;
}
