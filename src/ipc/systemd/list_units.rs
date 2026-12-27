impl super::Systemd {
	/**
		List all units that are available
	*/
	pub async fn list_units(&mut self)
		-> Result<Vec<(UnitContext, UnitRuntime)>, super::SystemdError>
	{
		let mut stream = std::pin::pin!(self.connection.list_units(
			None,
			None,
			None,
			None,
		)
			.await
			.map_err(super::SystemdError::ZlinkError)
			?
		);

		use futures_util::StreamExt;

		let mut ret = vec![];

		while let Some(v) = stream.next().await {
			ret
				.push(
					v
						.map_err(super::SystemdError::ZlinkError)
						?
				);
		};

		Ok(ret)
	}
}

#[zlink::proxy(
	interface	= "io.systemd.Unit",
)]
trait Unit {
	#[zlink(
		more,
		rename	= "List",
	)]
	async fn list_units(
		&mut self,
		name:		Option<String>,
		pid:		Option<ProcessId>,
		cgroup:		Option<String>,
		#[zlink(rename = "invocationID")]
		instance_id:	Option<String>,
	) -> zlink::Result<impl zlink::futures_util::Stream<Item = zlink::Result<(UnitContext, UnitRuntime)>>>;
}


/*
	Below are types that are automatically generated
*/
/*
Rust types for the `io.systemd.Unit` varlink interface (systemd).

Generated from varlink introspection data. Covers `UnitContext`, `UnitRuntime`,
and every type they transitively reference. Compatible with `zlink` (serde-based).

Wire field names are preserved with `#[serde(rename = "...")]`; optional
fields serialize as omitted when `None` so the same types can be sent back
to systemd (e.g. via `SetProperties` / `StartTransient`).
*/

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub enum CGroupDevicePolicy {
	#[serde(rename = "auto")]
	Auto,
	#[serde(rename = "closed")]
	Closed,
	#[serde(rename = "strict")]
	Strict,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub enum ManagedOOMMode {
	#[serde(rename = "auto")]
	Auto,
	#[serde(rename = "kill")]
	Kill,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub enum ManagedOOMPreference {
	#[serde(rename = "none")]
	None,
	#[serde(rename = "avoid")]
	Avoid,
	#[serde(rename = "omit")]
	Omit,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub enum CGroupPressureWatch {
	#[serde(rename = "no")]
	No,
	#[serde(rename = "yes")]
	Yes,
	#[serde(rename = "auto")]
	Auto,
	#[serde(rename = "skip")]
	Skip,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub enum CGroupController {
	#[serde(rename = "cpu")]
	Cpu,
	#[serde(rename = "cpuacct")]
	Cpuacct,
	#[serde(rename = "cpuset")]
	Cpuset,
	#[serde(rename = "io")]
	Io,
	#[serde(rename = "blkio")]
	Blkio,
	#[serde(rename = "memory")]
	Memory,
	#[serde(rename = "devices")]
	Devices,
	#[serde(rename = "pids")]
	Pids,
	#[serde(rename = "bpf_firewall")]
	BpfFirewall,
	#[serde(rename = "bpf_devices")]
	BpfDevices,
	#[serde(rename = "bpf_foreign")]
	BpfForeign,
	#[serde(rename = "bpf_socket_bind")]
	BpfSocketBind,
	#[serde(rename = "bpf_restrict_network_interfaces")]
	BpfRestrictNetworkInterfaces,
	#[serde(rename = "bpf_bind_network_interface")]
	BpfBindNetworkInterface,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub enum CPUSetPartition {
	#[serde(rename = "member")]
	Member,
	#[serde(rename = "root")]
	Root,
	#[serde(rename = "isolated")]
	Isolated,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub enum ExecInputType {
	#[serde(rename = "null")]
	Null,
	#[serde(rename = "tty")]
	Tty,
	#[serde(rename = "tty_force")]
	TtyForce,
	#[serde(rename = "tty_fail")]
	TtyFail,
	#[serde(rename = "socket")]
	Socket,
	#[serde(rename = "fd")]
	Fd,
	#[serde(rename = "data")]
	Data,
	#[serde(rename = "file")]
	File,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub enum ExecOutputType {
	#[serde(rename = "inherit")]
	Inherit,
	#[serde(rename = "null")]
	Null,
	#[serde(rename = "tty")]
	Tty,
	#[serde(rename = "kmsg")]
	Kmsg,
	#[serde(rename = "kmsg_console")]
	KmsgConsole,
	#[serde(rename = "journal")]
	Journal,
	#[serde(rename = "journal_console")]
	JournalConsole,
	#[serde(rename = "socket")]
	Socket,
	#[serde(rename = "fd")]
	Fd,
	#[serde(rename = "file")]
	File,
	#[serde(rename = "append")]
	Append,
	#[serde(rename = "truncate")]
	Truncate,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub enum ExecUtmpMode {
	#[serde(rename = "init")]
	Init,
	#[serde(rename = "login")]
	Login,
	#[serde(rename = "user")]
	User,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub enum ExecPreserveMode {
	#[serde(rename = "no")]
	No,
	#[serde(rename = "yes")]
	Yes,
	#[serde(rename = "restart")]
	Restart,
	#[serde(rename = "on_success")]
	OnSuccess,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub enum ExecKeyringMode {
	#[serde(rename = "inherit")]
	Inherit,
	#[serde(rename = "private")]
	Private,
	#[serde(rename = "shared")]
	Shared,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub enum MemoryTHP {
	#[serde(rename = "inherit")]
	Inherit,
	#[serde(rename = "disable")]
	Disable,
	#[serde(rename = "madvise")]
	Madvise,
	#[serde(rename = "system")]
	System,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub enum ProtectProc {
	#[serde(rename = "default")]
	Default,
	#[serde(rename = "noaccess")]
	Noaccess,
	#[serde(rename = "invisible")]
	Invisible,
	#[serde(rename = "ptraceable")]
	Ptraceable,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub enum ProcSubset {
	#[serde(rename = "all")]
	All,
	#[serde(rename = "pid")]
	Pid,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub enum ProtectSystem {
	#[serde(rename = "no")]
	No,
	#[serde(rename = "yes")]
	Yes,
	#[serde(rename = "full")]
	Full,
	#[serde(rename = "strict")]
	Strict,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub enum ProtectHome {
	#[serde(rename = "no")]
	No,
	#[serde(rename = "yes")]
	Yes,
	#[serde(rename = "read_only")]
	ReadOnly,
	#[serde(rename = "tmpfs")]
	Tmpfs,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub enum PrivateTmp {
	#[serde(rename = "no")]
	No,
	#[serde(rename = "connected")]
	Connected,
	#[serde(rename = "disconnected")]
	Disconnected,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub enum PrivateUsers {
	#[serde(rename = "no")]
	No,
	#[serde(rename = "self")]
	Self_,
	#[serde(rename = "identity")]
	Identity,
	#[serde(rename = "full")]
	Full,
	#[serde(rename = "managed")]
	Managed,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub enum ProtectHostname {
	#[serde(rename = "no")]
	No,
	#[serde(rename = "yes")]
	Yes,
	#[serde(rename = "private")]
	Private,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub enum ProtectControlGroups {
	#[serde(rename = "no")]
	No,
	#[serde(rename = "yes")]
	Yes,
	#[serde(rename = "private")]
	Private,
	#[serde(rename = "strict")]
	Strict,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub enum PrivatePIDs {
	#[serde(rename = "no")]
	No,
	#[serde(rename = "yes")]
	Yes,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub enum PrivateBPF {
	#[serde(rename = "no")]
	No,
	#[serde(rename = "yes")]
	Yes,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub enum CPUSchedulingPolicy {
	#[serde(rename = "other")]
	Other,
	#[serde(rename = "batch")]
	Batch,
	#[serde(rename = "idle")]
	Idle,
	#[serde(rename = "fifo")]
	Fifo,
	#[serde(rename = "ext")]
	Ext,
	#[serde(rename = "rr")]
	Rr,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub enum IOSchedulingClass {
	#[serde(rename = "none")]
	None,
	#[serde(rename = "realtime")]
	Realtime,
	#[serde(rename = "best_effort")]
	BestEffort,
	#[serde(rename = "idle")]
	Idle,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub enum NUMAPolicy {
	#[serde(rename = "default")]
	Default,
	#[serde(rename = "preferred")]
	Preferred,
	#[serde(rename = "bind")]
	Bind,
	#[serde(rename = "interleave")]
	Interleave,
	#[serde(rename = "local")]
	Local,
	#[serde(rename = "preferred_many")]
	PreferredMany,
	#[serde(rename = "weighted_interleave")]
	WeightedInterleave,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub enum MountPropagationFlag {
	#[serde(rename = "shared")]
	Shared,
	#[serde(rename = "slave")]
	Slave,
	#[serde(rename = "private")]
	Private,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub enum KillMode {
	#[serde(rename = "control_group")]
	ControlGroup,
	#[serde(rename = "process")]
	Process,
	#[serde(rename = "mixed")]
	Mixed,
	#[serde(rename = "none")]
	None,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub enum AutomountResult {
	#[serde(rename = "success")]
	Success,
	#[serde(rename = "resources")]
	Resources,
	#[serde(rename = "start_limit_hit")]
	StartLimitHit,
	#[serde(rename = "mount_start_limit_hit")]
	MountStartLimitHit,
	#[serde(rename = "unmounted")]
	Unmounted,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub enum MountResult {
	#[serde(rename = "success")]
	Success,
	#[serde(rename = "resources")]
	Resources,
	#[serde(rename = "timeout")]
	Timeout,
	#[serde(rename = "exit_code")]
	ExitCode,
	#[serde(rename = "signal")]
	Signal,
	#[serde(rename = "core_dump")]
	CoreDump,
	#[serde(rename = "start_limit_hit")]
	StartLimitHit,
	#[serde(rename = "protocol")]
	Protocol,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub enum PathType {
	#[serde(rename = "PathExists")]
	PathExists,
	#[serde(rename = "PathExistsGlob")]
	PathExistsGlob,
	#[serde(rename = "DirectoryNotEmpty")]
	DirectoryNotEmpty,
	#[serde(rename = "PathChanged")]
	PathChanged,
	#[serde(rename = "PathModified")]
	PathModified,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub enum PathResult {
	#[serde(rename = "success")]
	Success,
	#[serde(rename = "resources")]
	Resources,
	#[serde(rename = "start_limit_hit")]
	StartLimitHit,
	#[serde(rename = "unit_start_limit_hit")]
	UnitStartLimitHit,
	#[serde(rename = "trigger_limit_hit")]
	TriggerLimitHit,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub enum OOMPolicy {
	#[serde(rename = "continue")]
	Continue,
	#[serde(rename = "stop")]
	Stop,
	#[serde(rename = "kill")]
	Kill,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub enum ScopeResult {
	#[serde(rename = "success")]
	Success,
	#[serde(rename = "resources")]
	Resources,
	#[serde(rename = "timeout")]
	Timeout,
	#[serde(rename = "oom_kill")]
	OomKill,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub enum SocketBindIPv6Only {
	#[serde(rename = "default")]
	Default,
	#[serde(rename = "both")]
	Both,
	#[serde(rename = "ipv6_only")]
	Ipv6Only,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub enum SocketTimestamping {
	#[serde(rename = "off")]
	Off,
	#[serde(rename = "us")]
	Us,
	#[serde(rename = "ns")]
	Ns,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub enum SocketDeferTrigger {
	#[serde(rename = "no")]
	No,
	#[serde(rename = "yes")]
	Yes,
	#[serde(rename = "patient")]
	Patient,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub enum SocketResult {
	#[serde(rename = "success")]
	Success,
	#[serde(rename = "resources")]
	Resources,
	#[serde(rename = "timeout")]
	Timeout,
	#[serde(rename = "exit_code")]
	ExitCode,
	#[serde(rename = "signal")]
	Signal,
	#[serde(rename = "core_dump")]
	CoreDump,
	#[serde(rename = "start_limit_hit")]
	StartLimitHit,
	#[serde(rename = "trigger_limit_hit")]
	TriggerLimitHit,
	#[serde(rename = "service_start_limit_hit")]
	ServiceStartLimitHit,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub enum SwapResult {
	#[serde(rename = "success")]
	Success,
	#[serde(rename = "resources")]
	Resources,
	#[serde(rename = "timeout")]
	Timeout,
	#[serde(rename = "exit_code")]
	ExitCode,
	#[serde(rename = "signal")]
	Signal,
	#[serde(rename = "core_dump")]
	CoreDump,
	#[serde(rename = "start_limit_hit")]
	StartLimitHit,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub enum TimerBase {
	#[serde(rename = "OnActiveUSec")]
	OnActiveUSec,
	#[serde(rename = "OnBootUSec")]
	OnBootUSec,
	#[serde(rename = "OnStartupUSec")]
	OnStartupUSec,
	#[serde(rename = "OnUnitActiveUSec")]
	OnUnitActiveUSec,
	#[serde(rename = "OnUnitInactiveUSec")]
	OnUnitInactiveUSec,
	#[serde(rename = "OnCalendar")]
	OnCalendar,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub enum TimerResult {
	#[serde(rename = "success")]
	Success,
	#[serde(rename = "resources")]
	Resources,
	#[serde(rename = "start_limit_hit")]
	StartLimitHit,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub enum CollectMode {
	#[serde(rename = "inactive")]
	Inactive,
	#[serde(rename = "inactive_or_failed")]
	InactiveOrFailed,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub enum EmergencyAction {
	#[serde(rename = "none")]
	None,
	#[serde(rename = "exit")]
	Exit,
	#[serde(rename = "exit_force")]
	ExitForce,
	#[serde(rename = "reboot")]
	Reboot,
	#[serde(rename = "reboot_force")]
	RebootForce,
	#[serde(rename = "reboot_immediate")]
	RebootImmediate,
	#[serde(rename = "poweroff")]
	Poweroff,
	#[serde(rename = "poweroff_force")]
	PoweroffForce,
	#[serde(rename = "poweroff_immediate")]
	PoweroffImmediate,
	#[serde(rename = "soft_reboot")]
	SoftReboot,
	#[serde(rename = "soft_reboot_force")]
	SoftRebootForce,
	#[serde(rename = "kexec")]
	Kexec,
	#[serde(rename = "kexec_force")]
	KexecForce,
	#[serde(rename = "halt")]
	Halt,
	#[serde(rename = "halt_force")]
	HaltForce,
	#[serde(rename = "halt_immediate")]
	HaltImmediate,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub enum NotifyAccess {
	#[serde(rename = "none")]
	None,
	#[serde(rename = "all")]
	All,
	#[serde(rename = "exec")]
	Exec,
	#[serde(rename = "main")]
	Main,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub enum ServiceExitType {
	#[serde(rename = "main")]
	Main,
	#[serde(rename = "cgroup")]
	Cgroup,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub enum ServiceRestart {
	#[serde(rename = "no")]
	No,
	#[serde(rename = "on_success")]
	OnSuccess,
	#[serde(rename = "on_failure")]
	OnFailure,
	#[serde(rename = "on_abnormal")]
	OnAbnormal,
	#[serde(rename = "on_watchdog")]
	OnWatchdog,
	#[serde(rename = "on_abort")]
	OnAbort,
	#[serde(rename = "always")]
	Always,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub enum ServiceRestartMode {
	#[serde(rename = "normal")]
	Normal,
	#[serde(rename = "direct")]
	Direct,
	#[serde(rename = "debug")]
	Debug,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub enum ServiceResult {
	#[serde(rename = "success")]
	Success,
	#[serde(rename = "resources")]
	Resources,
	#[serde(rename = "protocol")]
	Protocol,
	#[serde(rename = "timeout")]
	Timeout,
	#[serde(rename = "exit_code")]
	ExitCode,
	#[serde(rename = "signal")]
	Signal,
	#[serde(rename = "core_dump")]
	CoreDump,
	#[serde(rename = "watchdog")]
	Watchdog,
	#[serde(rename = "start_limit_hit")]
	StartLimitHit,
	#[serde(rename = "oom_kill")]
	OomKill,
	#[serde(rename = "exec_condition")]
	ExecCondition,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub enum ServiceTimeoutFailureMode {
	#[serde(rename = "terminate")]
	Terminate,
	#[serde(rename = "abort")]
	Abort,
	#[serde(rename = "kill")]
	Kill,
}

/** Service type */
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub enum ServiceType {
	#[serde(rename = "simple")]
	Simple,
	#[serde(rename = "exec")]
	Exec,
	#[serde(rename = "forking")]
	Forking,
	#[serde(rename = "oneshot")]
	Oneshot,
	#[serde(rename = "dbus")]
	Dbus,
	#[serde(rename = "notify")]
	Notify,
	/** Like notify, but also implements a reload protocol via SIGHUP. */
	#[serde(rename = "notify_reload")]
	NotifyReload,
	#[serde(rename = "idle")]
	Idle,
}

/** Job mode */
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub enum JobMode {
	#[serde(rename = "fail")]
	Fail,
	#[serde(rename = "lenient")]
	Lenient,
	#[serde(rename = "replace")]
	Replace,
	#[serde(rename = "replace_irreversibly")]
	ReplaceIrreversibly,
	#[serde(rename = "isolate")]
	Isolate,
	#[serde(rename = "flush")]
	Flush,
	#[serde(rename = "ignore_dependencies")]
	IgnoreDependencies,
	#[serde(rename = "ignore_requirements")]
	IgnoreRequirements,
	#[serde(rename = "triggering")]
	Triggering,
	#[serde(rename = "restart_dependencies")]
	RestartDependencies,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct RateLimit {
	/** The ratelimit interval */
	#[serde(rename = "intervalUSec")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub interval_usec: Option<i64>,
	/** The ratelimit burst */
	#[serde(rename = "burst")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub burst: Option<i64>,
}

/** An object to represent a unit's conditions */
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct Condition {
	/** The condition type */
	#[serde(rename = "type")]
	pub r#type: String,
	/** Whether the condition is a triggering condition */
	#[serde(rename = "trigger")]
	pub trigger: bool,
	/** Whether the result of the condition is negated */
	#[serde(rename = "negate")]
	pub negate: bool,
	/** The parameter passed to the condition */
	#[serde(rename = "parameter")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub parameter: Option<String>,
}

/** An object to represent a unit's context */
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct UnitContext {
	/** The unit type */
	#[serde(rename = "Type")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub r#type: Option<String>,
	/** The unit ID */
	#[serde(rename = "ID")]
	pub id: String,
	/** The aliases of this unit */
	#[serde(rename = "Names")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub names: Option<Vec<String>>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.unit.html#Description= */
	#[serde(rename = "Description")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub description: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.unit.html#Documentation= */
	#[serde(rename = "Documentation")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub documentation: Option<Vec<String>>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.unit.html#Wants= */
	#[serde(rename = "Wants")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub wants: Option<Vec<String>>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.unit.html#WantedBy= */
	#[serde(rename = "WantedBy")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub wanted_by: Option<Vec<String>>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.unit.html#Requires= */
	#[serde(rename = "Requires")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub requires: Option<Vec<String>>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.unit.html#WantedBy= */
	#[serde(rename = "RequiredBy")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub required_by: Option<Vec<String>>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.unit.html#Requisite= */
	#[serde(rename = "Requisite")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub requisite: Option<Vec<String>>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.unit.html#Requisite= */
	#[serde(rename = "RequisiteOf")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub requisite_of: Option<Vec<String>>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.unit.html#BindsTo= */
	#[serde(rename = "BindsTo")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub binds_to: Option<Vec<String>>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.unit.html#BindsTo= */
	#[serde(rename = "BoundBy")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub bound_by: Option<Vec<String>>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.unit.html#PartOf= */
	#[serde(rename = "PartOf")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub part_of: Option<Vec<String>>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.unit.html#PartOf= */
	#[serde(rename = "ConsistsOf")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub consists_of: Option<Vec<String>>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.unit.html#Upholds= */
	#[serde(rename = "Upholds")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub upholds: Option<Vec<String>>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.unit.html#WantedBy= */
	#[serde(rename = "UpheldBy")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub upheld_by: Option<Vec<String>>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.unit.html#Conflicts= */
	#[serde(rename = "Conflicts")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub conflicts: Option<Vec<String>>,
	/** The ConflictedBy= dependencies of this unit */
	#[serde(rename = "ConflictedBy")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub conflicted_by: Option<Vec<String>>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.unit.html#Before= */
	#[serde(rename = "Before")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub before: Option<Vec<String>>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.unit.html#Before= */
	#[serde(rename = "After")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub after: Option<Vec<String>>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.unit.html#OnFailure= */
	#[serde(rename = "OnFailure")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub on_failure: Option<Vec<String>>,
	/** The OnFailureOf= dependencies of this unit */
	#[serde(rename = "OnFailureOf")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub on_failure_of: Option<Vec<String>>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.unit.html#OnSuccess= */
	#[serde(rename = "OnSuccess")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub on_success: Option<Vec<String>>,
	/** The OnSuccessOf= dependencies of this unit */
	#[serde(rename = "OnSuccessOf")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub on_success_of: Option<Vec<String>>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.unit.html#PropagatesReloadTo= */
	#[serde(rename = "PropagatesReloadTo")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub propagates_reload_to: Option<Vec<String>>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.unit.html#PropagatesReloadTo= */
	#[serde(rename = "ReloadPropagatedFrom")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub reload_propagated_from: Option<Vec<String>>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.unit.html#PropagatesStopTo= */
	#[serde(rename = "PropagatesStopTo")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub propagates_stop_to: Option<Vec<String>>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.unit.html#PropagatesStopTo= */
	#[serde(rename = "StopPropagatedFrom")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub stop_propagated_from: Option<Vec<String>>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.unit.html#JoinsNamespaceOf= */
	#[serde(rename = "JoinsNamespaceOf")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub joins_namespace_of: Option<Vec<String>>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.unit.html#RequiresMountsFor= */
	#[serde(rename = "RequiresMountsFor")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub requires_mounts_for: Option<Vec<String>>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.unit.html#WantsMountsFor= */
	#[serde(rename = "WantsMountsFor")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub wants_mounts_for: Option<Vec<String>>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.unit.html#OnSuccessJobMode= */
	#[serde(rename = "OnSuccessJobMode")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub on_success_job_mode: Option<JobMode>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.unit.html#OnSuccessJobMode= */
	#[serde(rename = "OnFailureJobMode")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub on_failure_job_mode: Option<JobMode>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.unit.html#IgnoreOnIsolate= */
	#[serde(rename = "IgnoreOnIsolate")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub ignore_on_isolate: Option<bool>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.unit.html#StopWhenUnneeded= */
	#[serde(rename = "StopWhenUnneeded")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub stop_when_unneeded: Option<bool>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.unit.html#RefuseManualStart= */
	#[serde(rename = "RefuseManualStart")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub refuse_manual_start: Option<bool>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.unit.html#RefuseManualStart= */
	#[serde(rename = "RefuseManualStop")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub refuse_manual_stop: Option<bool>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.unit.html#AllowIsolate= */
	#[serde(rename = "AllowIsolate")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub allow_isolate: Option<bool>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.unit.html#DefaultDependencies= */
	#[serde(rename = "DefaultDependencies")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub default_dependencies: Option<bool>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.unit.html#SurviveFinalKillSignal= */
	#[serde(rename = "SurviveFinalKillSignal")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub survive_final_kill_signal: Option<bool>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.unit.html#CollectMode= */
	#[serde(rename = "CollectMode")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub collect_mode: Option<CollectMode>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.unit.html#FailureAction= */
	#[serde(rename = "FailureAction")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub failure_action: Option<EmergencyAction>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.unit.html#FailureAction= */
	#[serde(rename = "SuccessAction")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub success_action: Option<EmergencyAction>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.unit.html#FailureActionExitStatus= */
	#[serde(rename = "FailureActionExitStatus")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub failure_action_exit_status: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.unit.html#FailureActionExitStatus= */
	#[serde(rename = "SuccessActionExitStatus")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub success_action_exit_status: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.unit.html#JobTimeoutSec= */
	#[serde(rename = "JobTimeoutUSec")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub job_timeout_usec: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.unit.html#JobTimeoutSec= */
	#[serde(rename = "JobRunningTimeoutUSec")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub job_running_timeout_usec: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.unit.html#JobTimeoutAction= */
	#[serde(rename = "JobTimeoutAction")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub job_timeout_action: Option<EmergencyAction>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.unit.html#JobTimeoutAction= */
	#[serde(rename = "JobTimeoutRebootArgument")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub job_timeout_reboot_argument: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.unit.html#StartLimitIntervalSec=interval */
	#[serde(rename = "StartLimit")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub start_limit: Option<RateLimit>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.unit.html#StartLimitIntervalSec=interval */
	#[serde(rename = "StartLimitAction")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub start_limit_action: Option<EmergencyAction>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.unit.html#RebootArgument= */
	#[serde(rename = "RebootArgument")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub reboot_argument: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.unit.html#SourcePath= */
	#[serde(rename = "SourcePath")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub source_path: Option<String>,
	/** The conditions of this unit */
	#[serde(rename = "Conditions")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub conditions: Option<Vec<Condition>>,
	/** The asserts of this unit */
	#[serde(rename = "Asserts")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub asserts: Option<Vec<Condition>>,
	/** The Triggers= dependencies of this unit */
	#[serde(rename = "Triggers")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub triggers: Option<Vec<String>>,
	/** The TriggeredBy= dependencies of this unit */
	#[serde(rename = "TriggeredBy")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub triggered_by: Option<Vec<String>>,
	/** The SELinux context that is used to control access to the unit */
	#[serde(rename = "AccessSELinuxContext")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub access_selinux_context: Option<String>,
	/** The unit file path this unit was read from */
	#[serde(rename = "FragmentPath")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub fragment_path: Option<String>,
	/** The paths from which drop-in files were read for this unit */
	#[serde(rename = "DropInPaths")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub drop_in_paths: Option<Vec<String>>,
	/** The unit file preset for this unit */
	#[serde(rename = "UnitFilePreset")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub unit_file_preset: Option<String>,
	/** Whether this unit is transient */
	#[serde(rename = "Transient")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub transient: Option<bool>,
	/** Whether this unit is perpetual */
	#[serde(rename = "Perpetual")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub perpetual: Option<bool>,
	/** When true, logs about this unit will be at debug level regardless of other log level settings */
	#[serde(rename = "DebugInvocation")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub debug_invocation: Option<bool>,
	/** The cgroup context of the unit */
	#[serde(rename = "CGroup")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub cgroup: Option<CGroupContext>,
	/** The exec context of the unit */
	#[serde(rename = "Exec")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub exec: Option<ExecContext>,
	/** The kill context of the unit */
	#[serde(rename = "Kill")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub kill: Option<KillContext>,
	/** The service context of the unit (only for .service units) */
	#[serde(rename = "Service")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub service: Option<ServiceContext>,
	/** The automount context of the unit */
	#[serde(rename = "Automount")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub automount: Option<AutomountContext>,
	/** The mount context of the unit */
	#[serde(rename = "Mount")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub mount: Option<MountContext>,
	/** The path context of the unit */
	#[serde(rename = "Path")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub path: Option<PathContext>,
	/** The scope context of the unit */
	#[serde(rename = "Scope")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub scope: Option<ScopeContext>,
	/** The socket context of the unit */
	#[serde(rename = "Socket")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub socket: Option<SocketContext>,
	/** The swap context of the unit */
	#[serde(rename = "Swap")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub swap: Option<SwapContext>,
	/** The timer context of the unit */
	#[serde(rename = "Timer")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub timer: Option<TimerContext>,
}

/** An object to represent a unit's runtime information */
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct UnitRuntime {
	/** If not empty, the field contains the name of another unit that this unit follows in state */
	#[serde(rename = "Following")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub following: Option<String>,
	/** Reflects whether the configuration file of this unit has been loaded */
	#[serde(rename = "LoadState")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub load_state: Option<String>,
	/** Reflects whether the unit is currently active or not */
	#[serde(rename = "ActiveState")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub active_state: Option<String>,
	/** Reflects whether the unit is currently frozen or not */
	#[serde(rename = "FreezerState")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub freezer_state: Option<String>,
	/** Reflect more fine-grained state that is unit-type-specific */
	#[serde(rename = "SubState")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub sub_state: Option<String>,
	/** Reflects the install state of the unit file */
	#[serde(rename = "UnitFileState")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub unit_file_state: Option<String>,
	/** Timestamp when the firmware first began execution */
	#[serde(rename = "StateChangeTimestamp")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub state_change_timestamp: Option<Timestamp>,
	/** Timestamp when the unit entered active state */
	#[serde(rename = "ActiveEnterTimestamp")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub active_enter_timestamp: Option<Timestamp>,
	/** Timestamp when the unit exited active state */
	#[serde(rename = "ActiveExitTimestamp")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub active_exit_timestamp: Option<Timestamp>,
	/** Timestamp when the unit entered inactive state */
	#[serde(rename = "InactiveEnterTimestamp")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub inactive_enter_timestamp: Option<Timestamp>,
	/** Timestamp when the unit exited inactive state */
	#[serde(rename = "InactiveExitTimestamp")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub inactive_exit_timestamp: Option<Timestamp>,
	/** Reflects whether the unit can be started or not */
	#[serde(rename = "CanStart")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub can_start: Option<bool>,
	/** Reflects whether the unit can be stopped or not */
	#[serde(rename = "CanStop")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub can_stop: Option<bool>,
	/** Reflects whether the unit can be reloaded or not */
	#[serde(rename = "CanReload")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub can_reload: Option<bool>,
	/** Reflects whether the unit may be started in isolation mode */
	#[serde(rename = "CanIsolate")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub can_isolate: Option<bool>,
	/** Returns which unit resources can be cleaned up */
	#[serde(rename = "CanClean")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub can_clean: Option<Vec<String>>,
	/** Whether the unit supports the freeze operation */
	#[serde(rename = "CanFreeze")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub can_freeze: Option<bool>,
	/** Whether the unit supports live mounting */
	#[serde(rename = "CanLiveMount")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub can_live_mount: Option<bool>,
	/** The job ID of the job currently scheduled or being executed for this unit, if there is any. */
	#[serde(rename = "JobId")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub job_id: Option<i64>,
	/** Whether the configuration file this unit is loaded from (i.e. FragmentPath or SourcePath) has changed since the configuration was read and hence whether a configuration reload is recommended */
	#[serde(rename = "NeedDaemonReload")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub need_daemon_reload: Option<bool>,
	/** Condition result of the last time the configured conditions of this unit were checked */
	#[serde(rename = "ConditionResult")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub condition_result: Option<bool>,
	/** Assert result of the last time the configured asserts of this unit were checked */
	#[serde(rename = "AssertResult")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub assert_result: Option<bool>,
	/** The last time the configured conditions of the unit have been checked */
	#[serde(rename = "ConditionTimestamp")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub condition_timestamp: Option<Timestamp>,
	/** The last time the configured asserts of the unit have been checked */
	#[serde(rename = "AssertTimestamp")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub assert_timestamp: Option<Timestamp>,
	/** Current invocation ID */
	#[serde(rename = "InvocationID")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub invocation_id: Option<String>,
	/** Reflects whether the unit has been marked for reload, restart, etc. */
	#[serde(rename = "Markers")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub markers: Option<Vec<String>>,
	/** Provides details about why a unit was activated */
	#[serde(rename = "ActivationDetails")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub activation_details: Option<Vec<ActivationDetails>>,
	/** The cgroup runtime of the unit */
	#[serde(rename = "CGroup")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub cgroup: Option<CGroupRuntime>,
	/** The automount runtime of the unit */
	#[serde(rename = "Automount")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub automount: Option<AutomountRuntime>,
	/** The mount runtime of the unit */
	#[serde(rename = "Mount")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub mount: Option<MountRuntime>,
	/** The path runtime of the unit */
	#[serde(rename = "Path")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub path: Option<PathRuntime>,
	/** The scope runtime of the unit */
	#[serde(rename = "Scope")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub scope: Option<ScopeRuntime>,
	/** The service runtime of the unit */
	#[serde(rename = "Service")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub service: Option<ServiceRuntime>,
	/** The socket runtime of the unit */
	#[serde(rename = "Socket")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub socket: Option<SocketRuntime>,
	/** The swap runtime of the unit */
	#[serde(rename = "Swap")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub swap: Option<SwapRuntime>,
	/** The timer runtime of the unit */
	#[serde(rename = "Timer")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub timer: Option<TimerRuntime>,
}

/** A timestamp object consisting of both CLOCK_REALTIME and CLOCK_MONOTONIC timestamps */
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct Timestamp {
	/** Timestamp in µs in the CLOCK_REALTIME clock (wallclock) */
	#[serde(rename = "realtime")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub realtime: Option<i64>,
	/** Timestamp in µs in the CLOCK_MONOTONIC clock */
	#[serde(rename = "monotonic")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub monotonic: Option<i64>,
}

/** An object to represent a unit's activation details */
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct ActivationDetails {
	/** Trigger unit type */
	#[serde(rename = "type")]
	pub r#type: String,
	/** Trigger unit name */
	#[serde(rename = "name")]
	pub name: String,
}

/** An object for referencing UNIX processes */
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct ProcessId {
	/** Numeric UNIX PID value */
	#[serde(rename = "pid")]
	pub pid: i64,
	/** 64bit inode number of pidfd if known */
	#[serde(rename = "pidfdId")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub pidfd_id: Option<i64>,
	/** Boot ID of the system the inode number belongs to */
	#[serde(rename = "bootId")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub boot_id: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct CGroupTasksMax {
	/** The maximum amount of tasks */
	#[serde(rename = "value")]
	pub value: i64,
	/** The scaling factor */
	#[serde(rename = "scale")]
	pub scale: i64,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct CGroupIODeviceWeight {
	/** The device path */
	#[serde(rename = "path")]
	pub path: String,
	/** The device IO weight */
	#[serde(rename = "weight")]
	pub weight: i64,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct CGroupIODeviceLimit {
	/** The device path */
	#[serde(rename = "path")]
	pub path: String,
	/** The device IO limit */
	#[serde(rename = "limit")]
	pub limit: i64,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct CGroupIODeviceLatency {
	/** The device path */
	#[serde(rename = "path")]
	pub path: String,
	/** The device target latency */
	#[serde(rename = "targetUSec")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub target_usec: Option<i64>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct CGroupAddressPrefix {
	/** The address family */
	#[serde(rename = "family")]
	pub family: i64,
	/** The address */
	#[serde(rename = "address")]
	pub address: Vec<i64>,
	/** The address prefix length */
	#[serde(rename = "prefixLength")]
	pub prefix_length: i64,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct CGroupSocketBind {
	/** The address family */
	#[serde(rename = "family")]
	pub family: i64,
	/** The address protocol */
	#[serde(rename = "protocol")]
	pub protocol: String,
	/** The number of ports */
	#[serde(rename = "numberOfPorts")]
	pub number_of_ports: i64,
	/** The minimum port */
	#[serde(rename = "minimumPort")]
	pub minimum_port: i64,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct CGroupRestrictNetworkInterfaces {
	/** Whether this is an allow list */
	#[serde(rename = "isAllowList")]
	pub is_allow_list: bool,
	/** The list of interfaces */
	#[serde(rename = "interfaces")]
	pub interfaces: Vec<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct CGroupNFTSet {
	/** The source of this NFT set */
	#[serde(rename = "source")]
	pub source: String,
	/** The NFT protocol for this NFT set */
	#[serde(rename = "protocol")]
	pub protocol: String,
	/** The NFT table associated with this NFT set */
	#[serde(rename = "table")]
	pub table: String,
	/** The name of the NFT set */
	#[serde(rename = "set")]
	pub set: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct CGroupBPFProgram {
	/** The BPF program attach type */
	#[serde(rename = "attachType")]
	pub attach_type: String,
	/** The path to the BPF program */
	#[serde(rename = "path")]
	pub path: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct CGroupDeviceAllow {
	/** The device path */
	#[serde(rename = "path")]
	pub path: String,
	/** The device permissions */
	#[serde(rename = "permissions")]
	pub permissions: String,
}

/** CGroup context of a unit */
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct CGroupContext {
	/** Slice of the CGroup */
	#[serde(rename = "Slice")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub slice: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.resource-control.html#CPUWeight=weight */
	#[serde(rename = "CPUWeight")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub cpu_weight: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.resource-control.html#CPUWeight=weight */
	#[serde(rename = "StartupCPUWeight")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub startup_cpu_weight: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.resource-control.html#CPUQuota= */
	#[serde(rename = "CPUQuotaPerSecUSec")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub cpu_quota_per_sec_usec: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.resource-control.html#CPUQuotaPeriodSec= */
	#[serde(rename = "CPUQuotaPeriodUSec")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub cpu_quota_period_usec: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.resource-control.html#AllowedCPUs= */
	#[serde(rename = "AllowedCPUs")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub allowed_cpus: Option<Vec<i64>>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.resource-control.html#AllowedCPUs= */
	#[serde(rename = "StartupAllowedCPUs")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub startup_allowed_cpus: Option<Vec<i64>>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.resource-control.html#CPUSetPartition= */
	#[serde(rename = "CPUSetPartition")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub cpu_set_partition: Option<CPUSetPartition>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.resource-control.html#MemoryAccounting= */
	#[serde(rename = "MemoryAccounting")]
	pub memory_accounting: bool,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.resource-control.html#MemoryMin=bytes,%20MemoryLow=bytes */
	#[serde(rename = "MemoryMin")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub memory_min: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.resource-control.html#MemoryMin=bytes,%20MemoryLow=bytes */
	#[serde(rename = "MemoryLow")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub memory_low: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.resource-control.html#MemoryMin=bytes,%20MemoryLow=bytes */
	#[serde(rename = "StartupMemoryLow")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub startup_memory_low: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.resource-control.html#MemoryHigh=bytes */
	#[serde(rename = "MemoryHigh")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub memory_high: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.resource-control.html#MemoryHigh=bytes */
	#[serde(rename = "StartupMemoryHigh")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub startup_memory_high: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.resource-control.html#MemoryMax=bytes */
	#[serde(rename = "MemoryMax")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub memory_max: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.resource-control.html#MemoryMax=bytes */
	#[serde(rename = "StartupMemoryMax")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub startup_memory_max: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.resource-control.html#MemorySwapMax=bytes */
	#[serde(rename = "MemorySwapMax")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub memory_swap_max: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.resource-control.html#MemorySwapMax=bytes */
	#[serde(rename = "StartupMemorySwapMax")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub startup_memory_swap_max: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.resource-control.html#MemoryZSwapMax=bytes */
	#[serde(rename = "MemoryZSwapMax")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub memory_zswap_max: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.resource-control.html#MemoryZSwapMax=bytes */
	#[serde(rename = "StartupMemoryZSwapMax")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub startup_memory_zswap_max: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.resource-control.html#MemoryZSwapWriteback= */
	#[serde(rename = "MemoryZSwapWriteback")]
	pub memory_zswap_writeback: bool,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.resource-control.html#AllowedMemoryNodes= */
	#[serde(rename = "AllowedMemoryNodes")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub allowed_memory_nodes: Option<Vec<i64>>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.resource-control.html#AllowedMemoryNodes= */
	#[serde(rename = "StartupAllowedMemoryNodes")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub startup_allowed_memory_nodes: Option<Vec<i64>>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.resource-control.html#TasksAccounting= */
	#[serde(rename = "TasksAccounting")]
	pub tasks_accounting: bool,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.resource-control.html#TasksMax=N */
	#[serde(rename = "TasksMax")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub tasks_max: Option<CGroupTasksMax>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.resource-control.html#IOAccounting= */
	#[serde(rename = "IOAccounting")]
	pub io_accounting: bool,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.resource-control.html#IOWeight=weight */
	#[serde(rename = "IOWeight")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub io_weight: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.resource-control.html#IOWeight=weight */
	#[serde(rename = "StartupIOWeight")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub startup_io_weight: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.resource-control.html#IODeviceWeight=device%20weight */
	#[serde(rename = "IODeviceWeight")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub io_device_weight: Option<Vec<CGroupIODeviceWeight>>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.resource-control.html#IOReadBandwidthMax=device%20bytes */
	#[serde(rename = "IOReadBandwidthMax")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub io_read_bandwidth_max: Option<Vec<CGroupIODeviceLimit>>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.resource-control.html#IOReadBandwidthMax=device%20bytes */
	#[serde(rename = "IOWriteBandwidthMax")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub io_write_bandwidth_max: Option<Vec<CGroupIODeviceLimit>>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.resource-control.html#IOReadIOPSMax=device%20IOPS */
	#[serde(rename = "IOReadIOPSMax")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub io_read_iops_max: Option<Vec<CGroupIODeviceLimit>>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.resource-control.html#IOReadIOPSMax=device%20IOPS */
	#[serde(rename = "IOWriteIOPSMax")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub io_write_iops_max: Option<Vec<CGroupIODeviceLimit>>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.resource-control.html#IODeviceLatencyTargetSec=device%20target */
	#[serde(rename = "IODeviceLatencyTargetUSec")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub io_device_latency_target_usec: Option<Vec<CGroupIODeviceLatency>>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.resource-control.html#IPAccounting= */
	#[serde(rename = "IPAccounting")]
	pub ip_accounting: bool,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.resource-control.html#IPAddressAllow=ADDRESS%5B/PREFIXLENGTH%5D%E2%80%A6 */
	#[serde(rename = "IPAddressAllow")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub ip_address_allow: Option<Vec<CGroupAddressPrefix>>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.resource-control.html#IPAddressAllow=ADDRESS%5B/PREFIXLENGTH%5D%E2%80%A6 */
	#[serde(rename = "IPAddressDeny")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub ip_address_deny: Option<Vec<CGroupAddressPrefix>>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.resource-control.html#SocketBindAllow=bind-rule */
	#[serde(rename = "SocketBindAllow")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub socket_bind_allow: Option<Vec<CGroupSocketBind>>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.resource-control.html#SocketBindAllow=bind-rule */
	#[serde(rename = "SocketBindDeny")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub socket_bind_deny: Option<Vec<CGroupSocketBind>>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.resource-control.html#RestrictNetworkInterfaces= */
	#[serde(rename = "RestrictNetworkInterfaces")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub restrict_network_interfaces: Option<CGroupRestrictNetworkInterfaces>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.resource-control.html#BindNetworkInterface= */
	#[serde(rename = "BindNetworkInterface")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub bind_network_interface: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.resource-control.html#NFTSet=family:table:set */
	#[serde(rename = "NFTSet")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub nft_set: Option<Vec<CGroupNFTSet>>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.resource-control.html#IPIngressFilterPath=BPF_FS_PROGRAM_PATH */
	#[serde(rename = "IPIngressFilterPath")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub ip_ingress_filter_path: Option<Vec<String>>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.resource-control.html#IPIngressFilterPath=BPF_FS_PROGRAM_PATH */
	#[serde(rename = "IPEgressFilterPath")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub ip_egress_filter_path: Option<Vec<String>>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.resource-control.html#BPFProgram=type:program-path */
	#[serde(rename = "BPFProgram")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub bpf_program: Option<Vec<CGroupBPFProgram>>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.resource-control.html#DeviceAllow= */
	#[serde(rename = "DeviceAllow")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub device_allow: Option<Vec<CGroupDeviceAllow>>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.resource-control.html#DevicePolicy=auto%7Cclosed%7Cstrict */
	#[serde(rename = "DevicePolicy")]
	pub device_policy: CGroupDevicePolicy,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.resource-control.html#Delegate= */
	#[serde(rename = "Delegate")]
	pub delegate: bool,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.resource-control.html#DelegateSubgroup= */
	#[serde(rename = "DelegateSubgroup")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub delegate_subgroup: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.resource-control.html#DisableControllers= */
	#[serde(rename = "DelegateControllers")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub delegate_controllers: Option<Vec<CGroupController>>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.resource-control.html#DisableControllers= */
	#[serde(rename = "DisableControllers")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub disable_controllers: Option<Vec<CGroupController>>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.resource-control.html#ManagedOOMSwap=auto%7Ckill */
	#[serde(rename = "ManagedOOMSwap")]
	pub managed_oom_swap: ManagedOOMMode,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.resource-control.html#ManagedOOMSwap=auto%7Ckill */
	#[serde(rename = "ManagedOOMMemoryPressure")]
	pub managed_oom_memory_pressure: ManagedOOMMode,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.resource-control.html#ManagedOOMMemoryPressureLimit= */
	#[serde(rename = "ManagedOOMMemoryPressureLimit")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub managed_oom_memory_pressure_limit: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.resource-control.html#ManagedOOMMemoryPressureDurationSec= */
	#[serde(rename = "ManagedOOMMemoryPressureDurationUSec")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub managed_oom_memory_pressure_duration_usec: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.resource-control.html#ManagedOOMPreference=none%7Cavoid%7Comit */
	#[serde(rename = "ManagedOOMPreference")]
	pub managed_oom_preference: ManagedOOMPreference,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.resource-control.html#OOMRules= */
	#[serde(rename = "OOMRules")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub oom_rules: Option<Vec<String>>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.resource-control.html#MemoryPressureWatch= */
	#[serde(rename = "MemoryPressureWatch")]
	pub memory_pressure_watch: CGroupPressureWatch,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.resource-control.html#MemoryPressureThresholdSec= */
	#[serde(rename = "MemoryPressureThresholdUSec")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub memory_pressure_threshold_usec: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.resource-control.html#CPUPressureWatch= */
	#[serde(rename = "CPUPressureWatch")]
	pub cpu_pressure_watch: CGroupPressureWatch,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.resource-control.html#CPUPressureThresholdSec= */
	#[serde(rename = "CPUPressureThresholdUSec")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub cpu_pressure_threshold_usec: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.resource-control.html#IOPressureWatch= */
	#[serde(rename = "IOPressureWatch")]
	pub io_pressure_watch: CGroupPressureWatch,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.resource-control.html#IOPressureThresholdSec= */
	#[serde(rename = "IOPressureThresholdUSec")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub io_pressure_threshold_usec: Option<i64>,
	/** Reflects whether to forward coredumps for processes that crash within this cgroup */
	#[serde(rename = "CoredumpReceive")]
	pub coredump_receive: bool,
}

/** CGroup runtime of a unit */
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct CGroupRuntime {
	/** ID of the CGroup */
	#[serde(rename = "ID")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub id: Option<i64>,
	/** Path of the CGroup */
	#[serde(rename = "Path")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub path: Option<String>,
	/** The current amount of memory used by the cgroup, in bytes */
	#[serde(rename = "MemoryCurrent")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub memory_current: Option<i64>,
	/** The peak amount of memory used by the cgroup since its creation, in bytes */
	#[serde(rename = "MemoryPeak")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub memory_peak: Option<i64>,
	/** The current amount of swap space used by the cgroup, in bytes */
	#[serde(rename = "MemorySwapCurrent")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub memory_swap_current: Option<i64>,
	/** The peak amount of swap space used by the cgroup since its creation, in bytes */
	#[serde(rename = "MemorySwapPeak")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub memory_swap_peak: Option<i64>,
	/** The current amount of zswap space used by the cgroup, in bytes */
	#[serde(rename = "MemoryZSwapCurrent")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub memory_zswap_current: Option<i64>,
	/** The available memory for the cgroup, in bytes. */
	#[serde(rename = "MemoryAvailable")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub memory_available: Option<i64>,
	/** The effective maximum amount of memory allowed for the cgroup, in bytes */
	#[serde(rename = "EffectiveMemoryMax")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub effective_memory_max: Option<i64>,
	/** The effective high watermark for memory usage by the cgroup, in bytes */
	#[serde(rename = "EffectiveMemoryHigh")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub effective_memory_high: Option<i64>,
	/** Memory NUMA nodes that the cgroup is allowed to use */
	#[serde(rename = "EffectiveMemoryNodes")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub effective_memory_nodes: Option<Vec<i64>>,
	/** The total CPU usage time in nanoseconds (ns) for the cgroup */
	#[serde(rename = "CPUUsageNSec")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub cpu_usage_nsec: Option<i64>,
	/** NUMA nodes that the cgroup is allowed to use */
	#[serde(rename = "EffectiveCPUs")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub effective_cpus: Option<Vec<i64>>,
	/** The current number of tasks (i.e., processes or threads) running within the cgroup */
	#[serde(rename = "TasksCurrent")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub tasks_current: Option<i64>,
	/** The maximum number of tasks that the cgroup is allowed to run concurrently */
	#[serde(rename = "EffectiveTasksMax")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub effective_tasks_max: Option<i64>,
	/** The total number of bytes received by the cgroup's IP stack */
	#[serde(rename = "IPIngressBytes")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub ip_ingress_bytes: Option<i64>,
	/** The total number of incoming packets received by the cgroup's IP stack */
	#[serde(rename = "IPIngressPackets")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub ip_ingress_packets: Option<i64>,
	/** iThe total number of bytes sent by the cgroup's IP stack */
	#[serde(rename = "IPEgressBytes")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub ip_egress_bytes: Option<i64>,
	/** The total number of outgoing packets sent by the cgroup's IP stack */
	#[serde(rename = "IPEgressPackets")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub ip_egress_packets: Option<i64>,
	/** The total number of bytes read from block devices by the cgroup */
	#[serde(rename = "IOReadBytes")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub io_read_bytes: Option<i64>,
	/** The total number of read operations performed on block devices by the cgroup */
	#[serde(rename = "IOReadOperations")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub io_read_operations: Option<i64>,
	/** The total number of bytes written to block devices by the cgroup */
	#[serde(rename = "IOWriteBytes")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub io_write_bytes: Option<i64>,
	/** The total number of write operations performed on block devices by the cgroup */
	#[serde(rename = "IOWriteOperations")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub io_write_operations: Option<i64>,
	/** The number of processes of this unit killed by the kernel OOM killer */
	#[serde(rename = "OOMKills")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub oom_kills: Option<i64>,
	/** The number of processes of this unit killed by systemd-oomd */
	#[serde(rename = "ManagedOOMKills")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub managed_oom_kills: Option<i64>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct WorkingDirectory {
	/** The path to the working directory. Mutually exclusive with 'home' */
	#[serde(rename = "path")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub path: Option<String>,
	/** If true, use the configured user's home directory as the working directory. Mutually exclusive with 'path' */
	#[serde(rename = "home")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub home: Option<bool>,
	/** Whether the path to the working directory is allowed to not exist */
	#[serde(rename = "missingOK")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub missing_ok: Option<bool>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct PartitionMountOptions {
	/** The partition designator to which the options apply */
	#[serde(rename = "partitionDesignator")]
	pub partition_designator: String,
	/** The mount options for this partition */
	#[serde(rename = "options")]
	pub options: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct BindPath {
	/** The mount source path */
	#[serde(rename = "source")]
	pub source: String,
	/** The mount destination path */
	#[serde(rename = "destination")]
	pub destination: String,
	/** Whether a missing source path should be ignored */
	#[serde(rename = "ignoreEnoent")]
	pub ignore_enoent: bool,
	/** Mount options */
	#[serde(rename = "options")]
	pub options: Vec<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct MountImage {
	/** The path to the image to mount */
	#[serde(rename = "source")]
	pub source: String,
	/** The destination path where to mount the image */
	#[serde(rename = "destination")]
	pub destination: String,
	/** Whether failure to find the image is considered fatal */
	#[serde(rename = "ignoreEnoent")]
	pub ignore_enoent: bool,
	/** The mount options to use for the partitions of the image */
	#[serde(rename = "mountOptions")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub mount_options: Option<Vec<PartitionMountOptions>>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct ExtensionImage {
	/** The path to the extension image */
	#[serde(rename = "source")]
	pub source: String,
	/** Whether failure to find the extension image is considered fatal */
	#[serde(rename = "ignoreEnoent")]
	pub ignore_enoent: bool,
	/** The mount options to use for the partitions of the extension image */
	#[serde(rename = "mountOptions")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub mount_options: Option<Vec<PartitionMountOptions>>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct SELinuxContext {
	/** Whether failure to set the SELinux context is ignored */
	#[serde(rename = "ignore")]
	pub ignore: bool,
	/** The SELinux context */
	#[serde(rename = "context")]
	pub context: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct AppArmorProfile {
	/** Whether failure to configure the apparmor profile will be ignored */
	#[serde(rename = "ignore")]
	pub ignore: bool,
	/** The AppArmor profile */
	#[serde(rename = "profile")]
	pub profile: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct SmackProcessLabel {
	/** Whether failure to configure the smack process label will be ignored */
	#[serde(rename = "ignore")]
	pub ignore: bool,
	/** The smack process label */
	#[serde(rename = "label")]
	pub label: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct ResourceLimit {
	/** The soft resource limit. RLIM_INFINITY is mapped to unset value */
	#[serde(rename = "soft")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub soft: Option<i64>,
	/** The hard resource limit. RLIM_INFINITY is mapped to unset value */
	#[serde(rename = "hard")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub hard: Option<i64>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct ResourceLimitTable {
	/** See setrlimit(2) for details */
	#[serde(rename = "CPU")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub cpu: Option<ResourceLimit>,
	#[serde(rename = "FSIZE")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub fsize: Option<ResourceLimit>,
	#[serde(rename = "DATA")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub data: Option<ResourceLimit>,
	#[serde(rename = "STACK")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub stack: Option<ResourceLimit>,
	#[serde(rename = "CORE")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub core: Option<ResourceLimit>,
	#[serde(rename = "RSS")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub rss: Option<ResourceLimit>,
	#[serde(rename = "NOFILE")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub nofile: Option<ResourceLimit>,
	#[serde(rename = "AS")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub r#as: Option<ResourceLimit>,
	#[serde(rename = "NPROC")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub nproc: Option<ResourceLimit>,
	#[serde(rename = "MEMLOCK")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub memlock: Option<ResourceLimit>,
	#[serde(rename = "LOCKS")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub locks: Option<ResourceLimit>,
	#[serde(rename = "SIGPENDING")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub sigpending: Option<ResourceLimit>,
	#[serde(rename = "MSGQUEUE")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub msgqueue: Option<ResourceLimit>,
	#[serde(rename = "NICE")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub nice: Option<ResourceLimit>,
	#[serde(rename = "RTPRIO")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub rtprio: Option<ResourceLimit>,
	#[serde(rename = "RTTIME")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub rttime: Option<ResourceLimit>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct CPUAffinity {
	/** CPU affinity of the executed processes */
	#[serde(rename = "affinity")]
	pub affinity: Vec<i64>,
	/** CPU affinity from NUMA */
	#[serde(rename = "fromNUMA")]
	pub from_numa: bool,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct ExecDirectoryQuota {
	/** Whether the quota is accounted */
	#[serde(rename = "accounting")]
	pub accounting: bool,
	/** Whether the quota is enforced */
	#[serde(rename = "enforce")]
	pub enforce: bool,
	/** The absolute quota in bytes */
	#[serde(rename = "quotaAbsolute")]
	pub quota_absolute: i64,
	/** The scaling factor for the quota */
	#[serde(rename = "quotaScale")]
	pub quota_scale: i64,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct ExecDirectoryPath {
	/** The path to the directory */
	#[serde(rename = "path")]
	pub path: String,
	/** A list of symlinks pointing to the directory */
	#[serde(rename = "symlinks")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub symlinks: Option<Vec<String>>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct ExecDirectory {
	/** Exec directory paths */
	#[serde(rename = "paths")]
	pub paths: Vec<ExecDirectoryPath>,
	/** The access mode of the directory */
	#[serde(rename = "mode")]
	pub mode: i64,
	/** The quota for the directory */
	#[serde(rename = "quota")]
	pub quota: ExecDirectoryQuota,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct TemporaryFilesystem {
	/** The destination path where the temporary filesystem should be mounted */
	#[serde(rename = "path")]
	pub path: String,
	/** The mount options for the temporary filesystem */
	#[serde(rename = "options")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub options: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct AddressFamilyList {
	/** Whether the list of address families is an allow list */
	#[serde(rename = "isAllowList")]
	pub is_allow_list: bool,
	/** The list of address families */
	#[serde(rename = "addressFamilies")]
	pub address_families: Vec<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct FilesystemList {
	/** Whether the list of filesystems is an allow list */
	#[serde(rename = "isAllowList")]
	pub is_allow_list: bool,
	/** The list of filesystems */
	#[serde(rename = "filesystems")]
	pub filesystems: Vec<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct SystemCallList {
	/** Whether the list of system calls is an allow list */
	#[serde(rename = "isAllowList")]
	pub is_allow_list: bool,
	/** The list of system calls */
	#[serde(rename = "systemCalls")]
	pub system_calls: Vec<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct EnvironmentFile {
	/** The path to the environment file */
	#[serde(rename = "path")]
	pub path: String,
	/** Whether failure to read the environment file is fatal or not */
	#[serde(rename = "graceful")]
	pub graceful: bool,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct LogFilterPattern {
	/** Whether this pattern is an allow pattern */
	#[serde(rename = "isAllowList")]
	pub is_allow_list: bool,
	/** The filtering pattern */
	#[serde(rename = "pattern")]
	pub pattern: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct LoadCredential {
	/** The credential ID */
	#[serde(rename = "id")]
	pub id: String,
	/** The credential path */
	#[serde(rename = "path")]
	pub path: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct ImportCredential {
	/** The glob pattern to find credentials */
	#[serde(rename = "glob")]
	pub glob: String,
	/** The rename pattern to which matching credentials should be renamed */
	#[serde(rename = "rename")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub rename: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct SetCredential {
	/** The credential ID */
	#[serde(rename = "id")]
	pub id: String,
	/** The credential value encoded in base64 */
	#[serde(rename = "value")]
	pub value: String,
}

/** Exec context of a unit */
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct ExecContext {
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#ExecSearchPath= */
	#[serde(rename = "ExecSearchPath")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub exec_search_path: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#WorkingDirectory= */
	#[serde(rename = "WorkingDirectory")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub working_directory: Option<WorkingDirectory>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#RootDirectory= */
	#[serde(rename = "RootDirectory")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub root_directory: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#RootImage= */
	#[serde(rename = "RootImage")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub root_image: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#RootMStack= */
	#[serde(rename = "RootMStack")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub root_m_stack: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#RootImageOptions= */
	#[serde(rename = "RootImageOptions")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub root_image_options: Option<Vec<PartitionMountOptions>>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#RootEphemeral= */
	#[serde(rename = "RootEphemeral")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub root_ephemeral: Option<bool>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#RootHash= */
	#[serde(rename = "RootHash")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub root_hash: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#RootHash= */
	#[serde(rename = "RootHashPath")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub root_hash_path: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#RootHashSignature= */
	#[serde(rename = "RootHashSignature")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub root_hash_signature: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#RootHashSignature= */
	#[serde(rename = "RootHashSignaturePath")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub root_hash_signature_path: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#RootVerity= */
	#[serde(rename = "RootVerity")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub root_verity: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#RootImagePolicy= */
	#[serde(rename = "RootImagePolicy")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub root_image_policy: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#RootImagePolicy= */
	#[serde(rename = "MountImagePolicy")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub mount_image_policy: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#RootImagePolicy= */
	#[serde(rename = "ExtensionImagePolicy")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub extension_image_policy: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#MountAPIVFS= */
	#[serde(rename = "MountAPIVFS")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub mount_apivfs: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#BindLogSockets= */
	#[serde(rename = "BindLogSockets")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub bind_log_sockets: Option<bool>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#ProtectProc= */
	#[serde(rename = "ProtectProc")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub protect_proc: Option<ProtectProc>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#ProcSubset= */
	#[serde(rename = "ProcSubset")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub proc_subset: Option<ProcSubset>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#BindPaths= */
	#[serde(rename = "BindPaths")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub bind_paths: Option<Vec<BindPath>>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#BindPaths= */
	#[serde(rename = "BindReadOnlyPaths")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub bind_read_only_paths: Option<Vec<BindPath>>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#MountImages= */
	#[serde(rename = "MountImages")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub mount_images: Option<Vec<MountImage>>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#ExtensionImages= */
	#[serde(rename = "ExtensionImages")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub extension_images: Option<Vec<ExtensionImage>>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#ExtensionDirectories= */
	#[serde(rename = "ExtensionDirectories")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub extension_directories: Option<Vec<String>>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#User= */
	#[serde(rename = "User")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub user: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#User= */
	#[serde(rename = "Group")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub group: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#DynamicUser= */
	#[serde(rename = "DynamicUser")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub dynamic_user: Option<bool>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#SupplementaryGroups= */
	#[serde(rename = "SupplementaryGroups")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub supplementary_groups: Option<Vec<String>>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#SetLoginEnvironment= */
	#[serde(rename = "SetLoginEnvironment")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub set_login_environment: Option<bool>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#PAMName= */
	#[serde(rename = "PAMName")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub pam_name: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#CapabilityBoundingSet= */
	#[serde(rename = "CapabilityBoundingSet")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub capability_bounding_set: Option<Vec<String>>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#AmbientCapabilities= */
	#[serde(rename = "AmbientCapabilities")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub ambient_capabilities: Option<Vec<String>>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#NoNewPrivileges= */
	#[serde(rename = "NoNewPrivileges")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub no_new_privileges: Option<bool>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#SecureBits= */
	#[serde(rename = "SecureBits")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub secure_bits: Option<Vec<String>>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#SELinuxContext= */
	#[serde(rename = "SELinuxContext")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub selinux_context: Option<SELinuxContext>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#AppArmorProfile= */
	#[serde(rename = "AppArmorProfile")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub apparmor_profile: Option<AppArmorProfile>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#SmackProcessLabel= */
	#[serde(rename = "SmackProcessLabel")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub smack_process_label: Option<SmackProcessLabel>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#LimitCPU= */
	#[serde(rename = "Limits")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub limits: Option<ResourceLimitTable>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#UMask= */
	#[serde(rename = "UMask")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub umask: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#CoredumpFilter= */
	#[serde(rename = "CoredumpFilter")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub coredump_filter: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#KeyringMode= */
	#[serde(rename = "KeyringMode")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub keyring_mode: Option<ExecKeyringMode>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#OOMScoreAdjust= */
	#[serde(rename = "OOMScoreAdjust")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub oom_score_adjust: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#TimerSlackNSec= */
	#[serde(rename = "TimerSlackNSec")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub timer_slack_nsec: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#Personality= */
	#[serde(rename = "Personality")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub personality: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#IgnoreSIGPIPE= */
	#[serde(rename = "IgnoreSIGPIPE")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub ignore_sigpipe: Option<bool>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#Nice= */
	#[serde(rename = "Nice")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub nice: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#CPUSchedulingPolicy= */
	#[serde(rename = "CPUSchedulingPolicy")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub cpu_scheduling_policy: Option<CPUSchedulingPolicy>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#CPUSchedulingPriority= */
	#[serde(rename = "CPUSchedulingPriority")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub cpu_scheduling_priority: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#CPUSchedulingResetOnFork= */
	#[serde(rename = "CPUSchedulingResetOnFork")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub cpu_scheduling_reset_on_fork: Option<bool>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#CPUAffinity= */
	#[serde(rename = "CPUAffinity")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub cpu_affinity: Option<CPUAffinity>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#NUMAPolicy= */
	#[serde(rename = "NUMAPolicy")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub numa_policy: Option<NUMAPolicy>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#NUMAMask= */
	#[serde(rename = "NUMAMask")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub numa_mask: Option<Vec<i64>>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#IOSchedulingClass= */
	#[serde(rename = "IOSchedulingClass")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub io_scheduling_class: Option<IOSchedulingClass>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#IOSchedulingPriority= */
	#[serde(rename = "IOSchedulingPriority")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub io_scheduling_priority: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#MemoryKSM= */
	#[serde(rename = "MemoryKSM")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub memory_ksm: Option<bool>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#MemoryTHP= */
	#[serde(rename = "MemoryTHP")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub memory_thp: Option<MemoryTHP>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#ProtectSystem= */
	#[serde(rename = "ProtectSystem")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub protect_system: Option<ProtectSystem>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#ProtectHome= */
	#[serde(rename = "ProtectHome")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub protect_home: Option<ProtectHome>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#RuntimeDirectory= */
	#[serde(rename = "RuntimeDirectory")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub runtime_directory: Option<ExecDirectory>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#RuntimeDirectory= */
	#[serde(rename = "StateDirectory")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub state_directory: Option<ExecDirectory>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#RuntimeDirectory= */
	#[serde(rename = "CacheDirectory")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub cache_directory: Option<ExecDirectory>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#RuntimeDirectory= */
	#[serde(rename = "LogsDirectory")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub logs_directory: Option<ExecDirectory>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#RuntimeDirectory= */
	#[serde(rename = "ConfigurationDirectory")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub configuration_directory: Option<ExecDirectory>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#RuntimeDirectoryPreserve= */
	#[serde(rename = "RuntimeDirectoryPreserve")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub runtime_directory_preserve: Option<ExecPreserveMode>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#TimeoutCleanSec= */
	#[serde(rename = "TimeoutCleanUSec")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub timeout_clean_usec: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#ReadWritePaths= */
	#[serde(rename = "ReadWritePaths")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub read_write_paths: Option<Vec<String>>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#ReadWritePaths= */
	#[serde(rename = "ReadOnlyPaths")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub read_only_paths: Option<Vec<String>>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#ReadWritePaths= */
	#[serde(rename = "InaccessiblePaths")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub inaccessible_paths: Option<Vec<String>>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#ReadWritePaths= */
	#[serde(rename = "ExecPaths")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub exec_paths: Option<Vec<String>>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#ReadWritePaths= */
	#[serde(rename = "NoExecPaths")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub no_exec_paths: Option<Vec<String>>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#TemporaryFileSystem= */
	#[serde(rename = "TemporaryFileSystem")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub temporary_file_system: Option<Vec<TemporaryFilesystem>>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#PrivateTmp= */
	#[serde(rename = "PrivateTmp")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub private_tmp: Option<PrivateTmp>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#PrivateDevices= */
	#[serde(rename = "PrivateDevices")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub private_devices: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#PrivateNetwork= */
	#[serde(rename = "PrivateNetwork")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub private_network: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#NetworkNamespacePath= */
	#[serde(rename = "NetworkNamespacePath")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub network_namespace_path: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#PrivateIPC= */
	#[serde(rename = "PrivateIPC")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub private_ipc: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#IPCNamespacePath= */
	#[serde(rename = "IPCNamespacePath")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub ipc_namespace_path: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#PrivatePIDs= */
	#[serde(rename = "PrivatePIDs")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub private_pids: Option<PrivatePIDs>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#PrivateUsers= */
	#[serde(rename = "PrivateUsers")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub private_users: Option<PrivateUsers>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#UserNamespacePath= */
	#[serde(rename = "UserNamespacePath")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub user_namespace_path: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#ProtectHostname= */
	#[serde(rename = "ProtectHostname")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub protect_hostname: Option<ProtectHostname>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#ProtectClock= */
	#[serde(rename = "ProtectClock")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub protect_clock: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#ProtectKernelTunables= */
	#[serde(rename = "ProtectKernelTunables")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub protect_kernel_tunables: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#ProtectKernelModules= */
	#[serde(rename = "ProtectKernelModules")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub protect_kernel_modules: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#ProtectKernelLogs= */
	#[serde(rename = "ProtectKernelLogs")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub protect_kernel_logs: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#ProtectControlGroups= */
	#[serde(rename = "ProtectControlGroups")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub protect_control_groups: Option<ProtectControlGroups>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#RestrictAddressFamilies= */
	#[serde(rename = "RestrictAddressFamilies")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub restrict_address_families: Option<AddressFamilyList>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#RestrictFileSystems= */
	#[serde(rename = "RestrictFilesystems")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub restrict_filesystems: Option<FilesystemList>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#RestrictNamespaces= */
	#[serde(rename = "RestrictNamespaces")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub restrict_namespaces: Option<Vec<String>>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#DelegateNamespaces= */
	#[serde(rename = "DelegateNamespaces")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub delegate_namespaces: Option<Vec<String>>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#PrivatePBF= */
	#[serde(rename = "PrivatePBF")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub private_pbf: Option<PrivateBPF>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#BPFDelegateCommands= */
	#[serde(rename = "BPFDelegateCommands")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub bpf_delegate_commands: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#BPFDelegateMaps= */
	#[serde(rename = "BPFDelegateMaps")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub bpf_delegate_maps: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#BPFDelegatePrograms= */
	#[serde(rename = "BPFDelegatePrograms")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub bpf_delegate_programs: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#BPFDelegateAttachments= */
	#[serde(rename = "BPFDelegateAttachments")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub bpf_delegate_attachments: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#LockPersonality= */
	#[serde(rename = "LockPersonality")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub lock_personality: Option<bool>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#MemoryDenyWriteExecute= */
	#[serde(rename = "MemoryDenyWriteExecute")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub memory_deny_write_execute: Option<bool>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#RestrictRealtime= */
	#[serde(rename = "RestrictRealtime")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub restrict_realtime: Option<bool>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#RestrictSUIDSGID= */
	#[serde(rename = "RestrictSUIDSGID")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub restrict_suidsgid: Option<bool>,
	/** Whether to remove all System V and POSIX IPC objects owned by the user and group this unit runs under */
	#[serde(rename = "RemoveIPC")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub remove_ipc: Option<bool>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#PrivateMounts= */
	#[serde(rename = "PrivateMounts")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub private_mounts: Option<bool>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#MountFlags= */
	#[serde(rename = "MountFlags")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub mount_flags: Option<MountPropagationFlag>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#SystemCallFilter= */
	#[serde(rename = "SystemCallFilter")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub system_call_filter: Option<SystemCallList>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#SystemCallErrorNumber= */
	#[serde(rename = "SystemCallErrorNumber")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub system_call_error_number: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#SystemCallArchitectures= */
	#[serde(rename = "SystemCallArchitectures")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub system_call_architectures: Option<Vec<String>>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#SystemCallLog= */
	#[serde(rename = "SystemCallLog")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub system_call_log: Option<SystemCallList>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#Environment= */
	#[serde(rename = "Environment")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub environment: Option<Vec<String>>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#EnvironmentFile= */
	#[serde(rename = "EnvironmentFiles")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub environment_files: Option<Vec<EnvironmentFile>>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#PassEnvironment= */
	#[serde(rename = "PassEnvironment")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub pass_environment: Option<Vec<String>>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#UnsetEnvironment= */
	#[serde(rename = "UnsetEnvironment")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub unset_environment: Option<Vec<String>>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#StandardInput= */
	#[serde(rename = "StandardInput")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub standard_input: Option<ExecInputType>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#StandardOutput= */
	#[serde(rename = "StandardOutput")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub standard_output: Option<ExecOutputType>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#StandardError= */
	#[serde(rename = "StandardError")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub standard_error: Option<ExecOutputType>,
	/** The file descriptor name to connect standard input to */
	#[serde(rename = "StandardInputFileDescriptorName")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub standard_input_file_descriptor_name: Option<String>,
	/** The file descriptor name to connect standard output to */
	#[serde(rename = "StandardOutputFileDescriptorName")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub standard_output_file_descriptor_name: Option<String>,
	/** The file descriptor name to connect standard error to */
	#[serde(rename = "StandardErrorFileDescriptorName")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub standard_error_file_descriptor_name: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#StandardInputText= */
	#[serde(rename = "StandardInputData")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub standard_input_data: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#LogLevelMax= */
	#[serde(rename = "LogLevelMax")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub log_level_max: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#LogExtraFields= */
	#[serde(rename = "LogExtraFields")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub log_extra_fields: Option<Vec<String>>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#LogRateLimitIntervalSec= */
	#[serde(rename = "LogRateLimit")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub log_rate_limit: Option<RateLimit>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#LogFilterPatterns= */
	#[serde(rename = "LogFilterPatterns")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub log_filter_patterns: Option<Vec<LogFilterPattern>>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#LogNamespace= */
	#[serde(rename = "LogNamespace")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub log_namespace: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#SyslogIdentifier= */
	#[serde(rename = "SyslogIdentifier")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub syslog_identifier: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#SyslogFacility= */
	#[serde(rename = "SyslogFacility")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub syslog_facility: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#SyslogLevel= */
	#[serde(rename = "SyslogLevel")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub syslog_level: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#SyslogLevelPrefix= */
	#[serde(rename = "SyslogLevelPrefix")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub syslog_level_prefix: Option<bool>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#TTYPath= */
	#[serde(rename = "TTYPath")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub tty_path: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#TTYReset= */
	#[serde(rename = "TTYReset")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub tty_reset: Option<bool>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#TTYVHangup= */
	#[serde(rename = "TTYVHangup")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub tty_vhangup: Option<bool>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#TTYRows= */
	#[serde(rename = "TTYRows")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub tty_rows: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#TTYRows= */
	#[serde(rename = "TTYColumns")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub tty_columns: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#TTYVTDisallocate= */
	#[serde(rename = "TTYVTDisallocate")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub ttyvt_disallocate: Option<bool>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#LoadCredential=ID:PATH */
	#[serde(rename = "LoadCredential")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub load_credential: Option<Vec<LoadCredential>>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#LoadCredential=ID:PATH */
	#[serde(rename = "LoadCredentialEncrypted")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub load_credential_encrypted: Option<Vec<LoadCredential>>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#ImportCredential=GLOB */
	#[serde(rename = "ImportCredential")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub import_credential: Option<Vec<ImportCredential>>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#SetCredential=ID:VALUE */
	#[serde(rename = "SetCredential")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub set_credential: Option<Vec<SetCredential>>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#SetCredential=ID:VALUE */
	#[serde(rename = "SetCredentialEncrypted")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub set_credential_encrypted: Option<Vec<SetCredential>>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#UtmpIdentifier= */
	#[serde(rename = "UtmpIdentifier")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub utmp_identifier: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man262systemd.exec.html#UtmpMode= */
	#[serde(rename = "UtmpMode")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub utmp_mode: Option<ExecUtmpMode>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct KillContext {
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.kill.html#KillMode= */
	#[serde(rename = "KillMode")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub kill_mode: Option<KillMode>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.kill.html#KillSignal= */
	#[serde(rename = "KillSignal")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub kill_signal: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.kill.html#RestartKillSignal= */
	#[serde(rename = "RestartKillSignal")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub restart_kill_signal: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.kill.html#SendSIGHUP= */
	#[serde(rename = "SendSIGHUP")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub send_sighup: Option<bool>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.kill.html#SendSIGKILL= */
	#[serde(rename = "SendSIGKILL")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub send_sigkill: Option<bool>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.kill.html#FinalKillSignal= */
	#[serde(rename = "FinalKillSignal")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub final_kill_signal: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.kill.html#WatchdogSignal= */
	#[serde(rename = "WatchdogSignal")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub watchdog_signal: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct AutomountContext {
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.automount.html#Where= */
	#[serde(rename = "Where")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub r#where: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.automount.html#ExtraOptions= */
	#[serde(rename = "ExtraOptions")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub extra_options: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.automount.html#DirectoryMode= */
	#[serde(rename = "DirectoryMode")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub directory_mode: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.automount.html#TimeoutIdleSec= */
	#[serde(rename = "TimeoutIdleUSec")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub timeout_idle_usec: Option<i64>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct AutomountRuntime {
	/** Result of automount operation */
	#[serde(rename = "Result")]
	pub result: AutomountResult,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct ExecCommand {
	/** Path */
	#[serde(rename = "path")]
	pub path: String,
	/** Arguments */
	#[serde(rename = "arguments")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub arguments: Option<Vec<String>>,
	/** Ignore failure of the command */
	#[serde(rename = "ignoreFailure")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub ignore_failure: Option<bool>,
	/** Run with full privileges */
	#[serde(rename = "privileged")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub privileged: Option<bool>,
	/** Skip setuid handling */
	#[serde(rename = "noSetuid")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub no_setuid: Option<bool>,
	/** Skip environment variable expansion */
	#[serde(rename = "noEnvExpand")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub no_env_expand: Option<bool>,
	/** Run via shell */
	#[serde(rename = "viaShell")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub via_shell: Option<bool>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct ExecCommandStatus {
	/** Process ID */
	#[serde(rename = "PID")]
	pub pid: ProcessId,
	/** Timestamp when the process started */
	#[serde(rename = "StartTimestamp")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub start_timestamp: Option<Timestamp>,
	/** Timestamp when the process exited */
	#[serde(rename = "ExitTimestamp")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub exit_timestamp: Option<Timestamp>,
	/** Timestamp when the process was handed off to the executor */
	#[serde(rename = "HandoffTimestamp")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub handoff_timestamp: Option<Timestamp>,
	/** Termination reason (si_code): CLD_EXITED, CLD_KILLED, CLD_DUMPED */
	#[serde(rename = "Code")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub code: Option<i64>,
	/** Exit code or signal number (si_status), meaning depends on Code */
	#[serde(rename = "Status")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub status: Option<i64>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct MountContext {
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.mount.html#What= */
	#[serde(rename = "What")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub what: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.mount.html#Where= */
	#[serde(rename = "Where")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub r#where: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.mount.html#Type= */
	#[serde(rename = "Type")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub r#type: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.mount.html#Options= */
	#[serde(rename = "Options")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub options: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.mount.html#SloppyOptions= */
	#[serde(rename = "SloppyOptions")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub sloppy_options: Option<bool>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.mount.html#LazyUnmount= */
	#[serde(rename = "LazyUnmount")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub lazy_unmount: Option<bool>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.mount.html#ReadWriteOnly= */
	#[serde(rename = "ReadWriteOnly")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub read_write_only: Option<bool>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.mount.html#ForceUnmount= */
	#[serde(rename = "ForceUnmount")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub force_unmount: Option<bool>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.mount.html#DirectoryMode= */
	#[serde(rename = "DirectoryMode")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub directory_mode: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.mount.html#TimeoutSec= */
	#[serde(rename = "TimeoutUSec")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub timeout_usec: Option<i64>,
	/** Mount command */
	#[serde(rename = "ExecMount")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub exec_mount: Option<ExecCommand>,
	/** Unmount command */
	#[serde(rename = "ExecUnmount")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub exec_unmount: Option<ExecCommand>,
	/** Remount command */
	#[serde(rename = "ExecRemount")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub exec_remount: Option<ExecCommand>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct MountRuntime {
	/** PID of the current mount/remount/etc process running */
	#[serde(rename = "ControlPID")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub control_pid: Option<ProcessId>,
	/** Result of mount operation */
	#[serde(rename = "Result")]
	pub result: MountResult,
	/** Result of remount operation */
	#[serde(rename = "ReloadResult")]
	pub reload_result: MountResult,
	/** Result of cleaning operation */
	#[serde(rename = "CleanResult")]
	pub clean_result: MountResult,
	/** Reference UID */
	#[serde(rename = "UID")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub uid: Option<i64>,
	/** Reference GID */
	#[serde(rename = "GID")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub gid: Option<i64>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct PathSpec {
	/** Path spec type */
	#[serde(rename = "type")]
	pub r#type: PathType,
	/** Path */
	#[serde(rename = "path")]
	pub path: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct PathContext {
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.path.html#PathExists= */
	#[serde(rename = "Paths")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub paths: Option<Vec<PathSpec>>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.path.html#Unit= */
	#[serde(rename = "Unit")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub unit: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.path.html#MakeDirectory= */
	#[serde(rename = "MakeDirectory")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub make_directory: Option<bool>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.path.html#DirectoryMode= */
	#[serde(rename = "DirectoryMode")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub directory_mode: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.path.html#TriggerLimitIntervalSec= */
	#[serde(rename = "TriggerLimit")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub trigger_limit: Option<RateLimit>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct PathRuntime {
	/** Result of path operation */
	#[serde(rename = "Result")]
	pub result: PathResult,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct ScopeContext {
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.scope.html#OOMPolicy= */
	#[serde(rename = "OOMPolicy")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub oom_policy: Option<OOMPolicy>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.scope.html#RuntimeMaxSec= */
	#[serde(rename = "RuntimeMaxUSec")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub runtime_max_usec: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.scope.html#RuntimeRandomizedExtraSec= */
	#[serde(rename = "RuntimeRandomizedExtraUSec")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub runtime_randomized_extra_usec: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.scope.html#TimeoutStopSec= */
	#[serde(rename = "TimeoutStopUSec")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub timeout_stop_usec: Option<i64>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct ScopeRuntime {
	/** Result of scope operation */
	#[serde(rename = "Result")]
	pub result: ScopeResult,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct SocketListen {
	/** Socket type */
	#[serde(rename = "type")]
	pub r#type: String,
	/** Socket address */
	#[serde(rename = "address")]
	pub address: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct SocketContext {
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.socket.html#ListenStream= */
	#[serde(rename = "Listen")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub listen: Option<Vec<SocketListen>>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.socket.html#SocketProtocol= */
	#[serde(rename = "SocketProtocol")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub socket_protocol: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.socket.html#BindIPv6Only= */
	#[serde(rename = "BindIPv6Only")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub bind_ipv6_only: Option<SocketBindIPv6Only>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.socket.html#Backlog= */
	#[serde(rename = "Backlog")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub backlog: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.socket.html#BindToDevice= */
	#[serde(rename = "BindToDevice")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub bind_to_device: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.socket.html#SocketUser= */
	#[serde(rename = "SocketUser")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub socket_user: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.socket.html#SocketUser= */
	#[serde(rename = "SocketGroup")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub socket_group: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.socket.html#SocketMode= */
	#[serde(rename = "SocketMode")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub socket_mode: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.socket.html#DirectoryMode= */
	#[serde(rename = "DirectoryMode")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub directory_mode: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.socket.html#Accept= */
	#[serde(rename = "Accept")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub accept: Option<bool>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.socket.html#Writable= */
	#[serde(rename = "Writable")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub writable: Option<bool>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.socket.html#FlushPending= */
	#[serde(rename = "FlushPending")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub flush_pending: Option<bool>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.socket.html#MaxConnections= */
	#[serde(rename = "MaxConnections")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub max_connections: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.socket.html#MaxConnectionsPerSource= */
	#[serde(rename = "MaxConnectionsPerSource")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub max_connections_per_source: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.socket.html#KeepAlive= */
	#[serde(rename = "KeepAlive")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub keep_alive: Option<bool>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.socket.html#KeepAliveTimeSec= */
	#[serde(rename = "KeepAliveTimeUSec")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub keep_alive_time_usec: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.socket.html#KeepAliveIntervalSec= */
	#[serde(rename = "KeepAliveIntervalUSec")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub keep_alive_interval_usec: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.socket.html#KeepAliveProbes= */
	#[serde(rename = "KeepAliveProbes")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub keep_alive_probes: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.socket.html#NoDelay= */
	#[serde(rename = "NoDelay")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub no_delay: Option<bool>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.socket.html#Priority= */
	#[serde(rename = "Priority")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub priority: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.socket.html#DeferAcceptSec= */
	#[serde(rename = "DeferAcceptUSec")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub defer_accept_usec: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.socket.html#ReceiveBuffer= */
	#[serde(rename = "ReceiveBuffer")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub receive_buffer: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.socket.html#SendBuffer= */
	#[serde(rename = "SendBuffer")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub send_buffer: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.socket.html#IPTOS= */
	#[serde(rename = "IPTOS")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub iptos: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.socket.html#IPTTL= */
	#[serde(rename = "IPTTL")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub ipttl: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.socket.html#Mark= */
	#[serde(rename = "Mark")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub mark: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.socket.html#ReusePort= */
	#[serde(rename = "ReusePort")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub reuse_port: Option<bool>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.socket.html#SmackLabel= */
	#[serde(rename = "SmackLabel")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub smack_label: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.socket.html#SmackLabelIPIn= */
	#[serde(rename = "SmackLabelIPIn")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub smack_label_ip_in: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.socket.html#SmackLabelIPOut= */
	#[serde(rename = "SmackLabelIPOut")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub smack_label_ip_out: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.socket.html#SELinuxContextFromNet= */
	#[serde(rename = "SELinuxContextFromNet")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub selinux_context_from_net: Option<bool>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.socket.html#PipeSize= */
	#[serde(rename = "PipeSize")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub pipe_size: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.socket.html#MessageQueueMaxMessages= */
	#[serde(rename = "MessageQueueMaxMessages")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub message_queue_max_messages: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.socket.html#MessageQueueMessageSize= */
	#[serde(rename = "MessageQueueMessageSize")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub message_queue_message_size: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.socket.html#FreeBind= */
	#[serde(rename = "FreeBind")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub free_bind: Option<bool>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.socket.html#Transparent= */
	#[serde(rename = "Transparent")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub transparent: Option<bool>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.socket.html#Broadcast= */
	#[serde(rename = "Broadcast")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub broadcast: Option<bool>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.socket.html#PassCredentials= */
	#[serde(rename = "PassCredentials")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub pass_credentials: Option<bool>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.socket.html#PassPIDFD= */
	#[serde(rename = "PassPIDFD")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub pass_pidfd: Option<bool>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.socket.html#PassSecurity= */
	#[serde(rename = "PassSecurity")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub pass_security: Option<bool>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.socket.html#PassPacketInfo= */
	#[serde(rename = "PassPacketInfo")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub pass_packet_info: Option<bool>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.socket.html#AcceptFileDescriptors= */
	#[serde(rename = "AcceptFileDescriptors")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub accept_file_descriptors: Option<bool>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.socket.html#Timestamping= */
	#[serde(rename = "Timestamping")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub timestamping: Option<SocketTimestamping>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.socket.html#TCPCongestion= */
	#[serde(rename = "TCPCongestion")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub tcp_congestion: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.socket.html#ExecStartPre= */
	#[serde(rename = "ExecStartPre")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub exec_start_pre: Option<Vec<ExecCommand>>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.socket.html#ExecStartPost= */
	#[serde(rename = "ExecStartPost")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub exec_start_post: Option<Vec<ExecCommand>>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.socket.html#ExecStopPre= */
	#[serde(rename = "ExecStopPre")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub exec_stop_pre: Option<Vec<ExecCommand>>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.socket.html#ExecStopPost= */
	#[serde(rename = "ExecStopPost")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub exec_stop_post: Option<Vec<ExecCommand>>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.socket.html#TimeoutSec= */
	#[serde(rename = "TimeoutUSec")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub timeout_usec: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.socket.html#RemoveOnStop= */
	#[serde(rename = "RemoveOnStop")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub remove_on_stop: Option<bool>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.socket.html#Symlinks= */
	#[serde(rename = "Symlinks")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub symlinks: Option<Vec<String>>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.socket.html#FileDescriptorName= */
	#[serde(rename = "FileDescriptorName")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub file_descriptor_name: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.socket.html#TriggerLimitIntervalSec= */
	#[serde(rename = "TriggerLimit")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub trigger_limit: Option<RateLimit>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.socket.html#PollLimitIntervalSec= */
	#[serde(rename = "PollLimit")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub poll_limit: Option<RateLimit>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.socket.html#DeferTrigger= */
	#[serde(rename = "DeferTrigger")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub defer_trigger: Option<SocketDeferTrigger>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.socket.html#DeferTriggerMaxSec= */
	#[serde(rename = "DeferTriggerMaxUSec")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub defer_trigger_max_usec: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.socket.html#PassFileDescriptorsToExec= */
	#[serde(rename = "PassFileDescriptorsToExec")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub pass_file_descriptors_to_exec: Option<bool>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct SocketRuntime {
	/** PID of the current socket control process */
	#[serde(rename = "ControlPID")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub control_pid: Option<ProcessId>,
	/** Result of socket operation */
	#[serde(rename = "Result")]
	pub result: SocketResult,
	/** Result of cleaning operation */
	#[serde(rename = "CleanResult")]
	pub clean_result: SocketResult,
	/** Number of current connections */
	#[serde(rename = "NConnections")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub n_connections: Option<i64>,
	/** Number of accepted connections */
	#[serde(rename = "NAccepted")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub n_accepted: Option<i64>,
	/** Number of refused connections */
	#[serde(rename = "NRefused")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub n_refused: Option<i64>,
	/** Reference UID */
	#[serde(rename = "UID")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub uid: Option<i64>,
	/** Reference GID */
	#[serde(rename = "GID")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub gid: Option<i64>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct SwapContext {
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.swap.html#What= */
	#[serde(rename = "What")]
	pub what: String,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.swap.html#Priority= */
	#[serde(rename = "Priority")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub priority: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.swap.html#Options= */
	#[serde(rename = "Options")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub options: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.swap.html#TimeoutSec= */
	#[serde(rename = "TimeoutUSec")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub timeout_usec: Option<i64>,
	/** Activate command */
	#[serde(rename = "ExecActivate")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub exec_activate: Option<ExecCommand>,
	/** Deactivate command */
	#[serde(rename = "ExecDeactivate")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub exec_deactivate: Option<ExecCommand>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct SwapRuntime {
	/** PID of the current swap control process */
	#[serde(rename = "ControlPID")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub control_pid: Option<ProcessId>,
	/** Result of swap operation */
	#[serde(rename = "Result")]
	pub result: SwapResult,
	/** Result of cleaning operation */
	#[serde(rename = "CleanResult")]
	pub clean_result: SwapResult,
	/** Reference UID */
	#[serde(rename = "UID")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub uid: Option<i64>,
	/** Reference GID */
	#[serde(rename = "GID")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub gid: Option<i64>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct TimerSpec {
	/** Timer base type */
	#[serde(rename = "base")]
	pub base: TimerBase,
	/** Timer value in microseconds (for monotonic timers) */
	#[serde(rename = "usec")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub usec: Option<i64>,
	/** Calendar specification string (for calendar timers) */
	#[serde(rename = "calendar")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub calendar: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct TimerContext {
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.timer.html#OnActiveSec= */
	#[serde(rename = "Timers")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub timers: Option<Vec<TimerSpec>>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.timer.html#Unit= */
	#[serde(rename = "Unit")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub unit: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.timer.html#OnClockChange= */
	#[serde(rename = "OnClockChange")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub on_clock_change: Option<bool>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.timer.html#OnClockChange= */
	#[serde(rename = "OnTimezoneChange")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub on_timezone_change: Option<bool>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.timer.html#AccuracySec= */
	#[serde(rename = "AccuracyUSec")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub accuracy_usec: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.timer.html#RandomizedDelaySec= */
	#[serde(rename = "RandomizedDelayUSec")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub randomized_delay_usec: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.timer.html#RandomizedOffsetSec= */
	#[serde(rename = "RandomizedOffsetUSec")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub randomized_offset_usec: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.timer.html#FixedRandomDelay= */
	#[serde(rename = "FixedRandomDelay")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub fixed_random_delay: Option<bool>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.timer.html#Persistent= */
	#[serde(rename = "Persistent")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub persistent: Option<bool>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.timer.html#WakeSystem= */
	#[serde(rename = "WakeSystem")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub wake_system: Option<bool>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.timer.html#RemainAfterElapse= */
	#[serde(rename = "RemainAfterElapse")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub remain_after_elapse: Option<bool>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.timer.html#DeferReactivation= */
	#[serde(rename = "DeferReactivation")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub defer_reactivation: Option<bool>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct TimerRuntime {
	/** Result of timer operation */
	#[serde(rename = "Result")]
	pub result: TimerResult,
	/** Next elapse time in realtime clock */
	#[serde(rename = "NextElapseUSecRealtime")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub next_elapse_usec_realtime: Option<i64>,
	/** Next elapse time in monotonic clock */
	#[serde(rename = "NextElapseUSecMonotonic")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub next_elapse_usec_monotonic: Option<i64>,
	/** Last time the timer triggered */
	#[serde(rename = "LastTriggerUSec")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub last_trigger_usec: Option<Timestamp>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct ExitStatusSet {
	/** Exit status codes */
	#[serde(rename = "statuses")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub statuses: Option<Vec<i64>>,
	/** Signal names */
	#[serde(rename = "signals")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub signals: Option<Vec<String>>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct OpenFile {
	/** Path to the file to open */
	#[serde(rename = "path")]
	pub path: String,
	/** Name for the file descriptor */
	#[serde(rename = "fileDescriptorName")]
	pub file_descriptor_name: String,
	/** Open file flags */
	#[serde(rename = "flags")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub flags: Option<i64>,
}

/** Service-specific context */
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct ServiceContext {
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.service.html#Type= */
	#[serde(rename = "Type")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub r#type: Option<ServiceType>,
	/** Index of a file descriptor passed along with the method call to connect to the service's standard input. Only settable at unit creation time via StartTransient(); never set in unit descriptions returned by List(). */
	#[serde(rename = "StandardInputFileDescriptor")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub standard_input_file_descriptor: Option<i64>,
	/** Index of a file descriptor passed along with the method call to connect to the service's standard output. Only settable at unit creation time via StartTransient(). */
	#[serde(rename = "StandardOutputFileDescriptor")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub standard_output_file_descriptor: Option<i64>,
	/** Index of a file descriptor passed along with the method call to connect to the service's standard error. Only settable at unit creation time via StartTransient(). */
	#[serde(rename = "StandardErrorFileDescriptor")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub standard_error_file_descriptor: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.service.html#ExitType= */
	#[serde(rename = "ExitType")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub exit_type: Option<ServiceExitType>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.service.html#Restart= */
	#[serde(rename = "Restart")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub restart: Option<ServiceRestart>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.service.html#RestartMode= */
	#[serde(rename = "RestartMode")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub restart_mode: Option<ServiceRestartMode>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.service.html#PIDFile= */
	#[serde(rename = "PIDFile")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub pid_file: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.service.html#RestartSec= */
	#[serde(rename = "RestartUSec")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub restart_usec: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.service.html#RestartSteps= */
	#[serde(rename = "RestartSteps")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub restart_steps: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.service.html#RestartMaxDelaySec= */
	#[serde(rename = "RestartMaxDelayUSec")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub restart_max_delay_usec: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.service.html#RestartRandomizedDelaySec= */
	#[serde(rename = "RestartRandomizedDelayUSec")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub restart_randomized_delay_usec: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.service.html#TimeoutStartSec= */
	#[serde(rename = "TimeoutStartUSec")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub timeout_start_usec: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.service.html#TimeoutStopSec= */
	#[serde(rename = "TimeoutStopUSec")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub timeout_stop_usec: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.service.html#TimeoutStartFailureMode= */
	#[serde(rename = "TimeoutStartFailureMode")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub timeout_start_failure_mode: Option<ServiceTimeoutFailureMode>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.service.html#TimeoutStopFailureMode= */
	#[serde(rename = "TimeoutStopFailureMode")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub timeout_stop_failure_mode: Option<ServiceTimeoutFailureMode>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.service.html#RuntimeMaxSec= */
	#[serde(rename = "RuntimeMaxUSec")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub runtime_max_usec: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.service.html#RuntimeRandomizedExtraSec= */
	#[serde(rename = "RuntimeRandomizedExtraUSec")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub runtime_randomized_extra_usec: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.service.html#WatchdogSec= */
	#[serde(rename = "WatchdogUSec")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub watchdog_usec: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.service.html#RemainAfterExit= */
	#[serde(rename = "RemainAfterExit")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub remain_after_exit: Option<bool>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.service.html#RootDirectoryStartOnly= */
	#[serde(rename = "RootDirectoryStartOnly")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub root_directory_start_only: Option<bool>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.service.html#GuessMainPID= */
	#[serde(rename = "GuessMainPID")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub guess_main_pid: Option<bool>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.service.html#SuccessExitStatus= */
	#[serde(rename = "SuccessExitStatus")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub success_exit_status: Option<ExitStatusSet>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.service.html#RestartPreventExitStatus= */
	#[serde(rename = "RestartPreventExitStatus")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub restart_prevent_exit_status: Option<ExitStatusSet>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.service.html#RestartForceExitStatus= */
	#[serde(rename = "RestartForceExitStatus")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub restart_force_exit_status: Option<ExitStatusSet>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.service.html#BusName= */
	#[serde(rename = "BusName")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub bus_name: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.service.html#NotifyAccess= */
	#[serde(rename = "NotifyAccess")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub notify_access: Option<NotifyAccess>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.service.html#FileDescriptorStoreMax= */
	#[serde(rename = "FileDescriptorStoreMax")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub file_descriptor_store_max: Option<i64>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.service.html#FileDescriptorStorePreserve= */
	#[serde(rename = "FileDescriptorStorePreserve")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub file_descriptor_store_preserve: Option<ExecPreserveMode>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.service.html#USBFunctionDescriptors= */
	#[serde(rename = "USBFunctionDescriptors")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub usb_function_descriptors: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.service.html#USBFunctionStrings= */
	#[serde(rename = "USBFunctionStrings")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub usb_function_strings: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.service.html#OOMPolicy= */
	#[serde(rename = "OOMPolicy")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub oom_policy: Option<OOMPolicy>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.service.html#OpenFile= */
	#[serde(rename = "OpenFile")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub open_file: Option<Vec<OpenFile>>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.service.html#ExtraFileDescriptorNames= */
	#[serde(rename = "ExtraFileDescriptorNames")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub extra_file_descriptor_names: Option<Vec<String>>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.service.html#ReloadSignal= */
	#[serde(rename = "ReloadSignal")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub reload_signal: Option<String>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.service.html#RefreshOnReload= */
	#[serde(rename = "RefreshOnReload")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub refresh_on_reload: Option<Vec<String>>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.service.html#ExecCondition= */
	#[serde(rename = "ExecCondition")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub exec_condition: Option<Vec<ExecCommand>>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.service.html#ExecStart= */
	#[serde(rename = "ExecStart")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub exec_start: Option<Vec<ExecCommand>>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.service.html#ExecStartPre= */
	#[serde(rename = "ExecStartPre")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub exec_start_pre: Option<Vec<ExecCommand>>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.service.html#ExecStartPost= */
	#[serde(rename = "ExecStartPost")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub exec_start_post: Option<Vec<ExecCommand>>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.service.html#ExecReload= */
	#[serde(rename = "ExecReload")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub exec_reload: Option<Vec<ExecCommand>>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.service.html#ExecReloadPost= */
	#[serde(rename = "ExecReloadPost")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub exec_reload_post: Option<Vec<ExecCommand>>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.service.html#ExecStop= */
	#[serde(rename = "ExecStop")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub exec_stop: Option<Vec<ExecCommand>>,
	/** https://www.freedesktop.org/software/systemd/man/262/systemd.service.html#ExecStopPost= */
	#[serde(rename = "ExecStopPost")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub exec_stop_post: Option<Vec<ExecCommand>>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct ServiceRuntime {
	/** Main process PID */
	#[serde(rename = "MainPID")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub main_pid: Option<ProcessId>,
	/** Control process PID */
	#[serde(rename = "ControlPID")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub control_pid: Option<ProcessId>,
	/** Status text set by the service */
	#[serde(rename = "StatusText")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub status_text: Option<String>,
	/** Status errno set by the service */
	#[serde(rename = "StatusErrno")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub status_errno: Option<i64>,
	/** Status D-Bus error set by the service */
	#[serde(rename = "StatusBusError")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub status_bus_error: Option<String>,
	/** Status Varlink error set by the service */
	#[serde(rename = "StatusVarlinkError")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub status_varlink_error: Option<String>,
	/** Result of service operation */
	#[serde(rename = "Result")]
	pub result: ServiceResult,
	/** Result of reload operation */
	#[serde(rename = "ReloadResult")]
	pub reload_result: ServiceResult,
	/** Result of cleaning operation */
	#[serde(rename = "CleanResult")]
	pub clean_result: ServiceResult,
	/** Result of live mount operation */
	#[serde(rename = "LiveMountResult")]
	pub live_mount_result: ServiceResult,
	/** Number of file descriptors in the store */
	#[serde(rename = "NFileDescriptorStore")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub n_file_descriptor_store: Option<i64>,
	/** Number of restarts */
	#[serde(rename = "NRestarts")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub n_restarts: Option<i64>,
	/** Next restart delay */
	#[serde(rename = "RestartUSecNext")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub restart_usec_next: Option<i64>,
	/** Timeout for abort */
	#[serde(rename = "TimeoutAbortUSec")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub timeout_abort_usec: Option<i64>,
	/** Main process execution status */
	#[serde(rename = "ExecMain")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub exec_main: Option<ExecCommandStatus>,
	/** Execution status of ExecCondition commands */
	#[serde(rename = "ExecConditionStatus")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub exec_condition_status: Option<Vec<ExecCommandStatus>>,
	/** Execution status of ExecStartPre commands */
	#[serde(rename = "ExecStartPreStatus")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub exec_start_pre_status: Option<Vec<ExecCommandStatus>>,
	/** Execution status of ExecStart commands */
	#[serde(rename = "ExecStartStatus")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub exec_start_status: Option<Vec<ExecCommandStatus>>,
	/** Execution status of ExecStartPost commands */
	#[serde(rename = "ExecStartPostStatus")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub exec_start_post_status: Option<Vec<ExecCommandStatus>>,
	/** Execution status of ExecReload commands */
	#[serde(rename = "ExecReloadStatus")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub exec_reload_status: Option<Vec<ExecCommandStatus>>,
	/** Execution status of ExecReloadPost commands */
	#[serde(rename = "ExecReloadPostStatus")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub exec_reload_post_status: Option<Vec<ExecCommandStatus>>,
	/** Execution status of ExecStop commands */
	#[serde(rename = "ExecStopStatus")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub exec_stop_status: Option<Vec<ExecCommandStatus>>,
	/** Execution status of ExecStopPost commands */
	#[serde(rename = "ExecStopPostStatus")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub exec_stop_post_status: Option<Vec<ExecCommandStatus>>,
	/** Reference UID */
	#[serde(rename = "UID")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub uid: Option<i64>,
	/** Reference GID */
	#[serde(rename = "GID")]
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub gid: Option<i64>,
}
