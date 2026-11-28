use crate::gui::{GuiApp, get_det_data};
use eframe::egui;
use egui::Ui;
use egui_extras::{Column, TableBuilder};

pub fn render_socket(app: &mut GuiApp, ui: &mut Ui) {
    let total_width = (ui.available_width() - 25.0).max(480.0);
    TableBuilder::new(ui)
        .striped(true)
        .sense(egui::Sense::click())
        .stick_to_bottom(true)
        .column(Column::exact(total_width * (70.0 / 480.0))) // NUM
        .column(Column::exact(total_width * (45.0 / 480.0))) // PID
        .column(Column::exact(total_width * (90.0 / 480.0))) //FAMILY
        .column(Column::exact(total_width * (100.0 / 480.0))) // TYPE
        .column(Column::remainder().at_least(30.0)) //PROCESS NAME
        .header(24.0, |mut header| {
            header.col(|ui| {
                ui.strong("NUM");
            });
            header.col(|ui| {
                ui.strong("PID");
            });
            header.col(|ui| {
                ui.strong("FAMILY");
            });

            header.col(|ui| {
                ui.strong("TYPE");
            });
            header.col(|ui| {
                ui.strong("NAME");
            });
        })
        .body(|body| {
            body.rows(20.0, app.sockets.len(), |mut row| {
                let idx = row.index();
                let s = &app.sockets[idx];
                row.col(|ui| {
                    ui.label((app.dropped_count + idx as u32 + 1).to_string());
                });
                row.col(|ui| {
                    ui.label(s.pid.to_string());
                });
                row.col(|ui| {
                    ui.label(s.family_name());
                });
                row.col(|ui| {
                    ui.label(s.type_name());
                });

                row.col(|ui| {
                    ui.label(s.comm_name());
                });
                if row.response().clicked() {
                    app.is_inf_click = true;
                    get_det_data(app, s.pid);
                }
            });
        });
    if app.is_inf_click {
        egui::Window::new("SOCKET").show(ui.ctx(), |ui| {
            if ui.button("close").clicked() {
                app.is_inf_click = false;
            }

            ui.label(&app.selected_info);
        });
    }
}

pub fn render_connect(app: &mut GuiApp, ui: &mut Ui) {
    let total_width = (ui.available_width() - 25.0).max(480.0);
    TableBuilder::new(ui)
        .striped(true)
        .sense(egui::Sense::click())
        .stick_to_bottom(true)
        .column(Column::exact(total_width * (30.0 / 480.0))) // NUM
        .column(Column::exact(total_width * (40.0 / 480.0))) // PID
        .column(Column::exact(total_width * (30.0 / 480.0))) // FD
        .column(Column::exact(total_width * (70.0 / 480.0))) //FAMILY
        .column(Column::exact(total_width * (120.0 / 480.0))) // ADDRESS
        .column(Column::exact(total_width * (70.0 / 480.0))) //PORT
        .column(Column::remainder().at_least(30.0)) // PROCESS NAME
        .header(24.0, |mut header| {
            header.col(|ui| {
                ui.strong("NUM");
            });
            header.col(|ui| {
                ui.strong("PID");
            });
            header.col(|ui| {
                ui.strong("FD");
            });
            header.col(|ui| {
                ui.strong("FAMILY");
            });
            header.col(|ui| {
                ui.strong("ADDRESS");
            });
            header.col(|ui| {
                ui.strong("PORT");
            });
            header.col(|ui| {
                ui.strong("NAME");
            });
        })
        .body(|body| {
            body.rows(20.0, app.connects.len(), |mut row| {
                let idx = row.index();
                let s = &app.connects[idx];
                row.col(|ui| {
                    ui.label((app.dropped_count_connect + idx as u32 + 1).to_string());
                });
                row.col(|ui| {
                    ui.label(s.pid.to_string());
                });
                row.col(|ui| {
                    ui.label(s.fd.to_string());
                });
                row.col(|ui| {
                    ui.label(s.family_name());
                });

                row.col(|ui| {
                    ui.label(s.addr_string());
                });
                row.col(|ui| {
                    ui.label(s.port_name());
                });
                row.col(|ui| {
                    ui.label(s.comm_name());
                });
                if row.response().clicked() {
                    app.is_inf_click = true;
                    get_det_data(app, s.pid);
                }
            });
        });
    if app.is_inf_click {
        egui::Window::new("BIND").show(ui.ctx(), |ui| {
            if ui.button("close").clicked() {
                app.is_inf_click = false;
            }

            ui.label(&app.selected_info);
        });
    }
}
pub fn render_listen(app: &mut GuiApp, ui: &mut Ui) {
    let total_width = (ui.available_width() - 25.0).max(480.0);
    TableBuilder::new(ui)
        .striped(true)
        .sense(egui::Sense::click())
        .stick_to_bottom(true)
        .column(Column::exact(total_width * (50.0 / 480.0))) // NUM
        .column(Column::exact(total_width * (90.0 / 480.0))) // PID
        .column(Column::exact(total_width * (50.0 / 480.0))) //FD
        .column(Column::exact(90.0)) // BACKLOG
        .column(Column::remainder().at_least(30.0)) // PROCESS NAME
        .header(24.0, |mut header| {
            header.col(|ui| {
                ui.strong("NUM");
            });
            header.col(|ui| {
                ui.strong("PID");
            });
            header.col(|ui| {
                ui.strong("FD");
            });
            header.col(|ui| {
                ui.strong("BACKLOG");
            });
            header.col(|ui| {
                ui.strong("NAME");
            });
        })
        .body(|body| {
            body.rows(20.0, app.listens.len(), |mut row| {
                let idx = row.index();
                let s = &app.listens[idx];
                row.col(|ui| {
                    ui.label((app.dropped_count_bind + idx as u32 + 1).to_string());
                });
                row.col(|ui| {
                    ui.label(s.pid.to_string());
                });
                row.col(|ui| {
                    ui.label(s.fd.to_string());
                });
                row.col(|ui| {
                    ui.label(s.backlog.to_string());
                });
                row.col(|ui| {
                    ui.label(s.comm_name());
                });

                if row.response().clicked() {
                    app.is_inf_click = true;
                    get_det_data(app, s.pid);
                }
            });
        });
    if app.is_inf_click {
        egui::Window::new("LISTEN").show(ui.ctx(), |ui| {
            if ui.button("close").clicked() {
                app.is_inf_click = false;
            }

            ui.label(&app.selected_info);
        });
    }
}

pub fn render_bind(app: &mut GuiApp, ui: &mut Ui) {
    let total_width = (ui.available_width() - 25.0).max(480.0);
    TableBuilder::new(ui)
        .striped(true)
        .sense(egui::Sense::click())
        .stick_to_bottom(true)
        .column(Column::exact(total_width * (30.0 / 480.0))) // NUM
        .column(Column::exact(total_width * (50.0 / 480.0))) // PID
        .column(Column::exact(total_width * (40.0 / 480.0))) // FD
        .column(Column::exact(total_width * (75.0 / 480.0))) //FAMILY
        .column(Column::exact(total_width * (100.0 / 480.0))) // ADDR
        .column(Column::exact(total_width * (75.0 / 480.0))) //PORT
        .column(Column::remainder().at_least(30.0)) // PROCESS NAME
        .header(24.0, |mut header| {
            header.col(|ui| {
                ui.strong("NUM");
            });
            header.col(|ui| {
                ui.strong("PID");
            });
            header.col(|ui| {
                ui.strong("FD");
            });

            header.col(|ui| {
                ui.strong("FAMILY");
            });
            header.col(|ui| {
                ui.strong("ADDRESS");
            });
            header.col(|ui| {
                ui.strong("PORT");
            });
            header.col(|ui| {
                ui.strong("NAME");
            });
        })
        .body(|body| {
            body.rows(20.0, app.binds.len(), |mut row| {
                let idx = row.index();
                let s = &app.binds[idx];
                row.col(|ui| {
                    ui.label((app.dropped_count_bind + idx as u32 + 1).to_string());
                });
                row.col(|ui| {
                    ui.label(s.pid.to_string());
                });
                row.col(|ui| {
                    ui.label(s.fd.to_string());
                });
                row.col(|ui| {
                    ui.label(s.family_name());
                });

                row.col(|ui| {
                    ui.label(s.addr_string());
                });
                row.col(|ui| {
                    ui.label(s.port_name());
                });
                row.col(|ui| {
                    ui.label(s.comm_name());
                });
                if row.response().clicked() {
                    app.is_inf_click = true;
                    get_det_data(app, s.pid);
                }
            });
        });
    if app.is_inf_click {
        egui::Window::new("BIND").show(ui.ctx(), |ui| {
            if ui.button("close").clicked() {
                app.is_inf_click = false;
            }

            ui.label(&app.selected_info);
        });
    }
}
