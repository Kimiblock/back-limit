pub async fn map_app(
	units:	Vec<super::list::UnitState>,
	states:	Vec<crate::ipc::portal::AppInfo>,
) -> Result<std::collections::HashMap<super::list::UnitState, crate::ipc::portal::AppInfo>, MapError> {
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
			if let Some(v) = re.captures(&unit.unit_name) {
				let app_id = &v["app_id"];

				ret.insert(app_id.to_string(), unit);
			};
		};
		ret
	};

	for state in states {
		match id_unit_mapper.remove(&state.app_id) {
			Some(v)	=> {
				ret.insert(v, state);
			}
			None	=> {
				eprintln!("Could not map {} to unit", &state.app_id);
			}
		}
	};

	Ok(ret)
}

#[derive(Debug, thiserror::Error)]
pub enum MapError {
	#[error("Could not create the REGEX filter: {0}")]
	RegexCreate(regex::Error),
}
