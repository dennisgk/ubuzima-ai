from pathlib import Path
p=Path('crates/ubuzima-app/src/lib.rs');s=p.read_text(encoding='utf8');s=s.replace('MaterialButton, MaterialChip, MaterialInput, MaterialProgress, MaterialSwitch,','MaterialButton, MaterialChip, MaterialInput, MaterialProgress, MaterialSwitch, MaterialIconButton,')
if 'MaterialIconButton' not in s.split('use ubuzima_core')[0]:s=s.replace('use ubuzima_core', 'use egui_material3::MaterialIconButton;\nuse ubuzima_core',1)
a=s.index('                if self.menu {',s.index('    fn shell('));brace=s.index('{',a);depth=1;b=brace+1
while depth:
 if s[b]=='{':depth+=1
 elif s[b]=='}':depth-=1
 b+=1
s=s[:a]+s[b:]
needle='''                        if r.clicked() {
                            self.menu = !self.menu;
                        }'''
replace=needle+'''
                        let mut open=self.menu;
                        egui::Popup::from_response(&r).open_bool(&mut open)
                            .align(egui::RectAlign::BOTTOM_END).width(200.)
                            .frame(egui::Frame::popup(ui.style()).corner_radius(16).inner_margin(8))
                            .show(|ui| {
                                ui.set_width(184.);
                                for (key,route) in [("AI",Route::AI),("Messages",Route::Messages),("Data",Route::Data),("Profile",Route::Profile)] {
                                    let item=if self.route.root()==route{MaterialButton::filled_tonal(self.t(key))}else{MaterialButton::text(self.t(key))};
                                    if ui.add(item.min_size(Vec2::new(184.,48.))).clicked(){self.route=route;self.drawer=false;ui.close();}
                                }
                            });
                        self.menu=open;'''
assert needle in s;s=s.replace(needle,replace,1)
old='''MaterialButton::text(self.t("back"))
                                    .small()
                                    .min_size(Vec2::splat(44.))'''
assert old in s;s=s.replace(old,'''MaterialIconButton::standard(self.t("back"))
                                    .svg_data(include_str!("../../../assets/icons/back.svg"))
                                    .size(44.)''',1)
a=s.index('    fn chat(');b=s.index('        for (message_index, message)',a)
s=s[:a]+'''    fn chat(&mut self, ui: &mut egui::Ui, i: usize) {
        if self.state.chats[i].demo {ui.colored_label(Color32::from_rgb(133,83,8),self.t("demo"));}
        else {
            ui.label(self.t("disclaimer"));
            ui.label(RichText::new(self.t("urgent")).size(14.).color(Color32::from_rgb(139,75,25)));
            let response=ui.add(MaterialButton::text(self.t("history")).min_size(Vec2::new(44.,44.)));
            if response.clicked(){self.drawer=!self.drawer;}
            let mut open=self.drawer;
            egui::Popup::from_response(&response).open_bool(&mut open)
                .width((ui.ctx().content_rect().width()-24.).min(320.))
                .frame(egui::Frame::popup(ui.style()).corner_radius(16).inner_margin(12))
                .show(|ui| {
                    ui.set_width((ui.ctx().content_rect().width()-48.).min(296.));
                    ui.strong(self.t("history"));
                    egui::ScrollArea::vertical().max_height(320.).show(ui,|ui|{
                        for j in 0..self.state.chats.len(){
                            if !self.state.chats[j].demo && button(ui,self.state.chats[j].title.clone()) {self.route=Route::Chat(j);ui.close();}
                        }
                    });
                    if button(ui,self.t("new")){self.new_chat();ui.close();}
                });
            self.drawer=open;
        }
'''+s[b:];p.write_text(s,encoding='utf8')
