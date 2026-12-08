//! Ordered suite frame coordinator. Keep this order: Proteus mapping, job polling,
//! simulator, programmer, then optional windows. Programmer may abort the frame.
use super::*;

impl Ide{
    pub(super) fn suite_windows(&mut self,ctx:&egui::Context){
        self.proteus_window(ctx);
        self.poll_programmer_job(ctx);
        self.poll_optional_assistant(ctx);
        self.simulator_window(ctx);
        if !self.programmer_window(ctx){return;}
        self.extension_library_window(ctx);
        self.assistant_window(ctx);
    }
}
