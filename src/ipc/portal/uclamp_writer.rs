impl super::State {
	pub async fn write_uclamp_max(&self, cgroup_path: std::path::PathBuf) {
		let uclamp_max_path = {
			let mut path = std::path::PathBuf::from("/sys/fs/cgroup");

			path.push(
				match cgroup_path.strip_prefix("/") {
					Ok(v)	=> v,
					Err(_)	=> &cgroup_path,
				}
			);

			path.push("cpu.uclamp.max");
			path
		};

		#[cfg(debug_assertions)]
		println!("Writing controller: {:?}", uclamp_max_path);

		let mut file = tokio::fs::OpenOptions::new()
			.read(false)
			.write(true)
			.truncate(true)
			.create(false)
			.mode(0o700)
			.open(&uclamp_max_path)
			.await
			.expect("Could not open cpu.uclamp.max");

		use tokio::io::AsyncWriteExt;

		let content = match self {
			Self::Active		=> {
				"100"
			}
			Self::Foreground	=> {
				"50"
			}
			Self::Background	=> {
				"0"
			}
		};

		file
			.write_all(content.as_bytes())
			.await
			.expect("Could not write uclamp file")
	}
}
