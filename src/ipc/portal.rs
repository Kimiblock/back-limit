pub mod monitor;

mod uclamp_writer;

/**
	Implements From for AppInfo
*/
mod app_info;

/**
	Abstracted application info containing sufficient data for main event loop and debug logging
*/
#[derive(Debug, PartialEq, Eq, Hash)]
pub struct AppInfo {
	/**
		State of the application
	*/
	pub state:	State,
	/**
		Application ID
	*/
	pub app_id:	String,
}

/**
	State describes the window state of the application.

	It can be Active (in focus), Foreground (window is shown, but not in focus) or Background
	(running without a window)
*/
#[derive(Debug, PartialEq, Eq, Hash)]
pub enum State {
	Active,
	Foreground,
	Background,
}
