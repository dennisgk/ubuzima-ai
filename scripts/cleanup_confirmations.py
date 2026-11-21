from pathlib import Path
p=Path('crates/ubuzima-app/src/lib.rs');s=p.read_text(encoding='utf8');start=s.index('    fn confirmation(');end=s.index('\n}\nimpl eframe::App',start)
replacement='''    fn confirmation(&mut self, ctx: &egui::Context) {
        if self.receiver.is_some() { self.confirm=None; return; }
        let Some(action)=self.confirm.clone() else {return};
        egui::Window::new(self.t("confirm"))
            .collapsible(false).resizable(false).default_width(280.)
            .anchor(egui::Align2::CENTER_CENTER,Vec2::ZERO)
            .show(ctx,|ui| {
                ui.set_max_width(280.);
                ui.label(if action.starts_with("share"){self.t("confirm_share")}else{self.t("confirm")});
                if action.starts_with("rename:") {ui.add(MaterialInput::outlined(&mut self.rename).max_length(80));}
                if button(ui,self.t("confirm")) {
                    if let Some((kind,index))=action.split_once(':') {
                        if let Ok(i)=index.parse::<usize>() {
                            match kind {
                                "chat" if i<self.state.chats.len()=>{self.state.chats.remove(i);self.route=Route::AI;self.active_chat=None;},
                                "form" if i<self.state.forms.len()=>{self.state.forms.remove(i);self.route=Route::Forms;},
                                "image" if i<self.state.images.len()=>{self.state.images.remove(i);self.route=Route::Images;},
                                "rename" if i<self.state.chats.len()=>self.state.chats[i].title=self.rename.chars().take(80).collect(),
                                "share" if i<self.state.chats.len()=> {
                                    if let Some(f)=self.state.forms.first() {
                                        let mut m=Message::new("user",format!("OPQRSTAA + Image Appendix · {} / 11 · {} images · LOCAL DEMO",f.answered_count(),self.state.images.len()));
                                        m.form=Some(f.id.clone());self.state.chats[i].messages.push(m);
                                    } else {self.notice=self.t("empty");}
                                },
                                _=>self.notice="Record no longer available".into()
                            }
                        }
                    } else if action=="shareform" && let Route::Review(j)=self.route {
                        let f=&self.state.forms[j];
                        let mut m=Message::new("user",format!("OPQRSTAA + Image Appendix · {} / 11 · LOCAL DEMO",f.answered_count()));m.form=Some(f.id.clone());
                        if let Some(i)=self.state.chats.iter().position(|c|c.demo){self.state.chats[i].messages.push(m);self.route=Route::Chat(i);}
                    }
                    self.confirm=None;self.persist();
                }
                if small(ui,self.t("cancel")) {self.confirm=None;}
            });
    }'''
s=s[:start]+replacement+s[end:];p.write_text(s,encoding='utf8')
p=Path('crates/ubuzima-core/src/inference.rs');s=p.read_text(encoding='utf8');s=s.replace('for j in 0..=h.len() {\n        d[0][j] = (j, 0, 0, j);\n    }','for (j,cell) in d[0].iter_mut().enumerate() { *cell=(j,0,0,j); }');p.write_text(s,encoding='utf8')
