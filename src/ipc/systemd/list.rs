pub async fn list(
	proxy:	&super::proxies::Manager1Proxy<'_>,
	bus:	&zbus::Connection,
) -> Result<Vec<UnitState>, zbus::Error> {
	let stats = proxy
		.list_units_by_patterns(
			vec!["active"],
			vec!["app-*.service", "app-*.scope"],
		)
		.await
		?;

	let mut ret = vec![];

	for stat in stats {
		ret.push(
			to_state(
				stat,
				&bus,
			)
				.await
				?
		);
	};

	Ok(ret)
}

/**
	Unit state gathered from the systemd service manager
*/
#[derive(PartialEq, Eq, Hash, Debug)]
pub struct UnitState {
	/**
		Unit name
	*/
	pub unit_name:		String,

	/**
		Type of the unit, scope or service
	*/
	pub unit_type:		UnitType,

	/**
		Owned Object path
	*/
	pub object_path:	zbus::OwnedObjectPath,
	/**
		control group path without the /sys/fs/cgroup prefix
	*/
	pub cgroup_path:	std::path::PathBuf,
}

/**
	Type of the unit
*/
#[derive(PartialEq, Eq, Hash, Debug)]
pub enum UnitType {
	Service,
	Scope,
}

async fn to_state(
	reply:	(String, String, String, String, String, String, zbus::OwnedObjectPath, u32, String, zbus::OwnedObjectPath),
	bus:	&zbus::Connection,
) -> Result<UnitState, zbus::Error> {
	let unit_name = reply.0;
	let object_path = reply.6;

	let unit_type = {
		if unit_name.ends_with(".service") {
			UnitType::Service
		} else if unit_name.ends_with(".scope") {
			UnitType::Scope
		} else {
			eprintln!("Could not determine unit type for {unit_name}");

			UnitType::Service
		}
	};

	#[cfg(debug_assertions)]
	println!("Inspecting unit {object_path:?}");

	let cgroup_path: std::path::PathBuf = match unit_type {
		UnitType::Service	=> {
			super::proxies::Service1Proxy::new(
				&bus,
				&object_path,
			)
				.await
				?
				.get_cgroup_path()
				.await
				?
				.into()
		}
		UnitType::Scope		=> {
			super::proxies::Scope1Proxy::new(
				&bus,
				&object_path,
			)
				.await
				?
				.get_cgroup_path()
				.await
				?
				.into()
		}
	};

	Ok(
		UnitState {
			unit_name,
			object_path,
			cgroup_path,
			unit_type,
		}
	)
}
