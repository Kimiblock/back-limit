pub async fn map_app(
	units:	Vec<(crate::ipc::systemd::list_units::UnitContext, crate::ipc::systemd::list_units::UnitRuntime)>,
	states:	Vec<crate::ipc::portal::AppInfo>,
) -> Result<std::collections::HashMap<UnitInfo, crate::ipc::portal::AppInfo>, MapError> {
	let mut ret = std::collections::HashMap::new();

	/*
		Map app_id to unit states
	*/
	let mut id_unit_mapper = {
		let re = regex::Regex::new(
			r"^app-(?:[^.]+-)?(?P<app_id>.+?)(?:@\d+)?\.(?:service|scope)$"
		)
			.map_err(MapError::RegexCreate)
			?;

		let mut ret = std::collections::HashMap::new();

		for unit in units {
			if ! unit.0.id.starts_with("app-") {
				continue;
			};

			if let Some(v) = re.captures(&unit.0.id) {
				let app_id = &v["app_id"];

				ret.insert(app_id.to_string(), unit);
			};
		};
		ret
	};

	for state in states {
		match id_unit_mapper.remove(&state.app_id) {
			Some(v)	=> {
				ret.insert(v.into(), state);
			}
			None	=> {
				eprintln!("Could not map {} to unit", &state.app_id);
			}
		}
	};

	Ok(ret)
}

/**
	Separate UnitInfo for info extraction without passing around UnitContext
*/
#[derive(PartialEq, Eq, Hash, Debug)]
pub struct UnitInfo {
	pub unit_name:	String,

	/**
		cgroup path without the sysfs mount point
	*/
	pub cgroup:	std::path::PathBuf,
}

impl From<(super::list_units::UnitContext, super::list_units::UnitRuntime)> for UnitInfo {
	fn from(value: (super::list_units::UnitContext, super::list_units::UnitRuntime)) -> Self {
		Self {
			unit_name:	value.0.id,
			cgroup:		value
				.1
				.cgroup
				.expect("Could not extract cgroup path")
				.path
				.expect("Could not extract cgroup path")
				.into(),
		}
	}
}

#[derive(Debug, thiserror::Error)]
pub enum MapError {
	#[error("Could not create the REGEX filter: {0}")]
	RegexCreate(regex::Error),
}
