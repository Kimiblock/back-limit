pub async fn map_app(
	units:	Vec<super::list::UnitState>,
	states:	Vec<crate::ipc::portal::AppInfo>,
) -> Result<std::collections::HashMap<crate::ipc::portal::AppInfo, Vec<super::list::UnitState>>, MapError> {
	/*
		Map app_id to unit states
	*/
	let mut id_unit_mapper = {
		let re = regex::Regex::new(
			r"^app-(?:[^.]+-)?(?P<app_id>.+?)(?:@\d+)?\.(?:service|scope)$"
		)
			.map_err(MapError::RegexCreate)
			?;

		let mut ret: std::collections::HashMap<String, Vec<super::list::UnitState>> = std::collections::HashMap::new();

		for unit in units {
			if let Some(v) = re.captures(&unit.unit_name.clone()) {
				let app_id = &v["app_id"];

				match ret.remove(app_id) {
					Some(mut v)	=> {
						v.push(unit);
						ret.insert(app_id.to_string(), v);
					}
					None	=> {
						ret.insert(app_id.to_string(), vec![unit]);
					}
				}
			};
		};
		ret
	};

	let mut ret = std::collections::HashMap::new();

	for state in states {
		match id_unit_mapper.remove(&state.app_id) {
			Some(v)	=> {
				ret.insert(state, v);
			}
			None	=> {
				continue;
			}
		};
	};

	Ok(ret)
}

#[derive(Debug, thiserror::Error)]
pub enum MapError {
	#[error("Could not create the REGEX filter: {0}")]
	RegexCreate(regex::Error),
}
