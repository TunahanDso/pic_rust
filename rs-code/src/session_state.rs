//! Independently owned simulator, programmer and optional integration sessions.
//! Defaults and existing behavior are preserved. No external I/O in invalidation.
use super::*;

pub(super) struct SimulationSession {
    pub(super) uart_studio: uart_studio::View,
    pub(super) instruments: virtual_instruments::View,
    pub(super) circuit_lab: virtual_circuit::View,
    pub(super) assembly_preview: assembly_scene::View,
    pub(super) package_view: package_view::View,
    pub(super) signal_view: signal_studio::View,
    pub(super) sim_budget: usize,
    pub(super) debug: bool,
    pub(super) machine: Option<Machine>,
    pub(super) running: bool,
    pub(super) breakpoint: String,
    pub(super) ram_bank: usize,
    pub(super) momentary: bool,
    pub(super) inspector: usize,
    pub(super) input_port: usize,
    pub(super) inputs: [u8;4],
    pub(super) sim_message: String,
}
impl Default for SimulationSession {
    fn default()->Self{Self{
        uart_studio: Default::default(),
        instruments: Default::default(),
        circuit_lab: Default::default(),
        assembly_preview: Default::default(),
        package_view: Default::default(),
        signal_view: Default::default(),
        sim_budget: 20000,
        debug: false,
        machine: None,
        running: false,
        breakpoint: "0000".into(),
        ram_bank: 0,
        momentary: false,
        inspector: 0,
        input_port: 0,
        inputs: [0;4],
        sim_message: String::new(),
    }}
}

pub(super) struct ProgrammerSession {
    pub(super) wiring_guide: assembly_scene::View,
    pub(super) firmware_only: bool,
    pub(super) programmer: bool,
    pub(super) ipe_path: String,
    pub(super) tool: String,
    pub(super) confirm_program: bool,
    pub(super) experimental_id: bool,
    pub(super) program_log: String,
    pub(super) program_job: Option<programmer::Job>,
    pub(super) program_report: Option<programmer::Report>,
    pub(super) program_dashboard: Option<programmer_dashboard::Session>,
    pub(super) program_live: String,
    pub(super) program_readback: Option<memory_tools::Image>,
    pub(super) program_memory_page: usize,
    pub(super) program_config_draft: String,
    pub(super) program_paths: Vec<PathBuf>,
    pub(super) program_voltage: String,
    pub(super) program_tool_power: bool,
    pub(super) program_setpoint: String,
    pub(super) program_low_load: bool,
    pub(super) program_pasted_log: String,
    pub(super) program_wiring: bool,
    pub(super) program_release: bool,
    pub(super) program_runtime: bool,
}
impl Default for ProgrammerSession {
    fn default()->Self{Self{
        wiring_guide: Default::default(),
        firmware_only: false,
        programmer: false,
        ipe_path: String::new(),
        tool: "PK3".into(),
        confirm_program: false,
        experimental_id: false,
        program_log: String::new(),
        program_job: None,
        program_report: None,
        program_dashboard: None,
        program_live: String::new(),
        program_readback: None,
        program_memory_page: 0,
        program_config_draft: String::new(),
        program_paths: Vec::new(),
        program_voltage: String::new(),
        program_tool_power: false,
        program_setpoint: "4.75".into(),
        program_low_load: false,
        program_pasted_log: String::new(),
        program_wiring: false,
        program_release: false,
        program_runtime: false,
    }}
}

pub(super) struct IntegrationSession {
    pub(super) proteus: proteus_bridge::View,
    pub(super) market: bool,
    pub(super) market_query: String,
    pub(super) assistant: bool,
    pub(super) model: String,
    pub(super) prompt: String,
    pub(super) answer: String,
    pub(super) include_source: bool,
    pub(super) ai_job: Option<suite::Job>,
}
impl Default for IntegrationSession {
    fn default()->Self{Self{
        proteus: Default::default(),
        market: false,
        market_query: String::new(),
        assistant: false,
        model: "qwen2.5-coder:3b".into(),
        prompt: String::new(),
        answer: String::new(),
        include_source: false,
        ai_job: None,
    }}
}

impl SimulationSession {
    /// Discard the stale machine and virtual UART view; retain UI preferences.
    pub(super) fn invalidate_build(&mut self) {
        self.uart_studio=Default::default();
        self.running=false;
        self.machine=None;
    }
}
impl ProgrammerSession {
    /// Revoke authorization tied to an old build. Do not start or cancel a job.
    /// Operator preferences, reports/logs not previously invalidated, and tool
    /// selection retain the existing semantics.
    pub(super) fn invalidate_build(&mut self) {
        self.wiring_guide.reset_confirmations();
        self.program_runtime=false;
        self.program_report=None;
        self.confirm_program=false;
        self.experimental_id=false;
    }
}

#[derive(Default)]
pub(super) struct Suite {
    pub(super) simulation: SimulationSession,
    pub(super) programming: ProgrammerSession,
    pub(super) integrations: IntegrationSession,
}
impl Suite {
    pub(super) fn invalidate_build(&mut self) {
        self.simulation.invalidate_build();
        self.programming.invalidate_build();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn session_defaults_and_invalidation_are_independent() {
        let mut s=Suite::default();
        assert_eq!(s.simulation.sim_budget,20000);
        assert_eq!(s.programming.tool,"PK3");
        assert_eq!(s.programming.program_setpoint,"4.75");
        assert_eq!(s.integrations.model,"qwen2.5-coder:3b");
        s.simulation.running=true;
        s.simulation.sim_budget=1234;
        s.simulation.breakpoint="0020".into();
        s.programming.confirm_program=true;
        s.programming.experimental_id=true;
        s.programming.program_runtime=true;
        s.programming.tool="PK5".into();
        s.programming.program_tool_power=true;
        s.programming.program_log="retained".into();
        s.integrations.prompt="retained draft".into();
        s.integrations.market=true;
        s.invalidate_build();
        assert!(!s.simulation.running);
        assert!(s.simulation.machine.is_none());
        assert_eq!(s.simulation.sim_budget,1234);
        assert_eq!(s.simulation.breakpoint,"0020");
        assert!(!s.programming.confirm_program&&!s.programming.experimental_id&&!s.programming.program_runtime);
        assert_eq!(s.programming.tool,"PK5");
        assert!(s.programming.program_tool_power);
        assert_eq!(s.programming.program_log,"retained");
        assert!(s.programming.program_job.is_none());
        assert_eq!(s.integrations.prompt,"retained draft");
        assert!(s.integrations.market);
    }
}
