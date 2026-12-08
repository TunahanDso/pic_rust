//! eframe lifecycle, keyboard dispatch, close handling and ordered frame rendering.
use super::*;

impl eframe::App for Ide{
    fn auto_save_interval(&self)->std::time::Duration{std::time::Duration::from_secs(10)}
    fn save(&mut self,storage:&mut dyn eframe::Storage){
        if let Some(r)=&self.recovery{if let Err(e)=r.write(&self.docs,self.allow_exit){self.log(e.to_string(),true);}}
        if let Ok(s)=serde_json::to_string(&self.settings){storage.set_string("rs-code-settings",s);}
    }
    fn update(&mut self,ctx:&egui::Context,_:&mut eframe::Frame){
        if self.suite.programming.program_job.is_some(){
            if ctx.input(|i|i.viewport().close_requested()){ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);}
            self.suite.programming.programmer=true;
            egui::CentralPanel::default().show(ctx,|ui|{ui.vertical_centered(|ui|{ui.heading("RS Hardware Diagnostics");ui.label(loc(self.settings.turkish,"Programming session active — workspace locked","Programlama oturumu aktif — çalışma alanı kilitli"));});});
            self.suite_windows(ctx);return;
        }
        if ctx.input(|i|i.viewport().close_requested())&&self.hardware.dirty(){ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);self.hardware.open=true;self.hardware.status="Save schematic or reload saved version before exiting".into();}
        else if ctx.input(|i|i.viewport().close_requested()) && !self.allow_exit && self.docs.iter().any(Doc::dirty){
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);self.close=Some(CloseAction::Exit);
        }
        if self.close.is_none()&&!self.new_project&&self.editing_manifest.is_none()&&!self.palette&&!self.shell.trust_open&&self.go_to.is_none(){
            if ctx.input_mut(|i|i.consume_key(Modifiers::COMMAND,Key::Comma)){self.action(Action::Preferences);}
            if ctx.input_mut(|i|i.consume_key(Modifiers::COMMAND.plus(Modifiers::SHIFT),Key::P)){self.palette=true;self.command_query.clear();}
            for (mods,key,action) in [(Modifiers::COMMAND,Key::N,Action::NewFile),(Modifiers::COMMAND,Key::O,Action::OpenFile),(Modifiers::COMMAND,Key::S,Action::Save),(Modifiers::COMMAND,Key::F,Action::Find),(Modifiers::COMMAND,Key::G,Action::GoTo),(Modifiers::NONE,Key::F7,Action::Build),(Modifiers::NONE,Key::F5,Action::BuildProject),(Modifiers::NONE,Key::F11,Action::Focus)]{
                if ctx.input_mut(|i|i.consume_key(mods,key)){self.action(action);}
            }
        }
        if self.close.is_none() && !self.new_project && self.editing_manifest.is_none() {
            let dropped=ctx.input(|i|i.raw.dropped_files.clone());
            for file in dropped {if let Some(p)=file.path {
                let result=match p.extension().and_then(|x|x.to_str()) {
                    Some("trs")=>self.load_project(&p),
                    Some("rs")=>self.open_doc(&p).map(|_|()),
                    _=>Err(loc(self.settings.turkish,"Drop .rs or .trs files only","Yalnızca .rs veya .trs dosyalarını bırakın").into()),
                };
                if let Err(e)=result{self.log(e,true);}
            }}
        }
        self.poll_shell(ctx);
        if self.shell.panel==Panel::Workspace && !self.home && !self.docs.is_empty() && self.book.is_none(){self.menu(ctx);}
        if self.shell.panel==Panel::Workspace&&!self.home&&!self.docs.is_empty(){
            if !self.settings.focus&&self.settings.show_console&&self.book.is_none(){self.console(ctx);}
            if self.book.is_none()&&!self.settings.focus&&self.settings.show_explorer{self.sidebar(ctx);}
        }
        self.update_check(false);
        if self.settings.live_check && !self.home && self.book.is_none(){ctx.request_repaint_after(std::time::Duration::from_millis(450));}
        self.center(ctx);self.dialogs(ctx);self.command_palette(ctx);self.tools_windows(ctx);self.suite_windows(ctx);self.avr_windows(ctx);self.lab_window(ctx);if self.suite.programming.program_job.is_none(){self.hardware_window(ctx);}
    }
}
