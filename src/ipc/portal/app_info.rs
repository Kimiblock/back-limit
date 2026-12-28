impl super::AppInfo {
	/**
		Convert from raw D-Bus state changes
	*/
	pub fn from_raw_bus(value: std::collections::HashMap<String, zbus::OwnedVariant>)
		-> Vec<super::AppInfo>
	{
		let mut ret = vec![];

		for (id, state) in value {
			let state: u32 = state
				.try_into()
				.expect("Could not deserialise state");

			/*
				https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.impl.portal.Background.html#getappstate
			*/
			let state = match state {
				0	=> {
					super::State::Background
				}
				1	=> {
					super::State::Foreground
				}
				2	=> {
					super::State::Active
				}
				v	=> {
					eprintln!("Unknown application state {v}");
					continue;
				}
			};

			ret.push(
				super::AppInfo {
					state,
					app_id:	id,
				}
			);
		};

		ret
	}
}
