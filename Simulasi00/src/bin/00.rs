
use eframe::egui;

// ======================================
// LOGIN APPLICATION
// ======================================

struct LoginApp {
    username: String,
    password: String,

    logged_in: bool,
    message: String,

    login_attempts: u32,
}

impl Default for LoginApp {
    fn default() -> Self {
        Self {
            username: String::new(),
            password: String::new(),

            logged_in: false,
            message: String::new(),

            login_attempts: 0,
        }
    }
}

// ======================================
// LOGIN VALIDATION
// ======================================

impl LoginApp {

    fn login(&mut self) {

        self.login_attempts += 1;

        if self.username == "admin"
            && self.password == "suminar123"
        {
            self.logged_in = true;
            self.message.clear();
            self.password.clear();

        } else {

            self.logged_in = false;

            self.message =
                "ACCESS DENIED - INVALID CREDENTIALS".to_string();

            self.password.clear();
        }
    }

    fn logout(&mut self) {

        self.logged_in = false;

        self.username.clear();
        self.password.clear();

        self.message.clear();
    }
}

// ======================================
// GUI APPLICATION
// eframe 0.38.0 menggunakan ui()
// ======================================

impl eframe::App for LoginApp {

    fn ui(
        &mut self,
        ui: &mut egui::Ui,
        _frame: &mut eframe::Frame,
    ) {

        let background = egui::Color32::from_rgb(12, 20, 32);

        let blue = egui::Color32::from_rgb(0, 160, 230);

        let white = egui::Color32::WHITE;

        let green = egui::Color32::from_rgb(0, 220, 120);

        let red = egui::Color32::from_rgb(255, 65, 65);

        egui::Frame::default()
            .fill(background)
            .inner_margin(30.0)
            .show(ui, |ui| {

                ui.set_min_width(440.0);

                ui.vertical_centered(|ui| {

                    ui.add_space(30.0);

                    // HEADER

                    ui.heading(
                        egui::RichText::new("BLUE TEAM SECURITY")
                            .size(28.0)
                            .color(blue)
                            .strong()
                    );

                    ui.label(
                        egui::RichText::new(
                            "AUTHENTICATION & ACCESS CONTROL"
                        )
                        .size(12.0)
                        .color(egui::Color32::GRAY)
                    );

                    ui.add_space(35.0);

                    // ==================================
                    // LOGIN PAGE
                    // ==================================

                    if !self.logged_in {

                        ui.label(
                            egui::RichText::new("SYSTEM LOGIN")
                                .size(22.0)
                                .color(white)
                                .strong()
                        );

                        ui.add_space(25.0);

                        // USERNAME

                        ui.with_layout(
                            egui::Layout::left_to_right(
                                egui::Align::Center
                            ),
                            |ui| {

                                ui.label(
                                    egui::RichText::new("USERNAME")
                                        .color(blue)
                                        .strong()
                                );

                            }
                        );

                        ui.add_space(5.0);

                        ui.add(
                            egui::TextEdit::singleline(
                                &mut self.username
                            )
                            .hint_text("Enter username")
                            .desired_width(320.0)
                        );

                        ui.add_space(20.0);

                        // PASSWORD

                        ui.with_layout(
                            egui::Layout::left_to_right(
                                egui::Align::Center
                            ),
                            |ui| {

                                ui.label(
                                    egui::RichText::new("PASSWORD")
                                        .color(blue)
                                        .strong()
                                );

                            }
                        );

                        ui.add_space(5.0);

                        let password_response = ui.add(
                            egui::TextEdit::singleline(
                                &mut self.password
                            )
                            .password(true)
                            .hint_text("Enter password")
                            .desired_width(320.0)
                        );

                        // ENTER TO LOGIN

                        if password_response.lost_focus()
                            && ui.input(|i| i.key_pressed(
                                egui::Key::Enter
                            ))
                        {
                            self.login();
                        }

                        ui.add_space(25.0);

                        // LOGIN BUTTON

                        let button = egui::Button::new(
                            egui::RichText::new("LOGIN")
                                .size(17.0)
                                .color(white)
                                .strong()
                        )
                        .fill(blue)
                        .min_size(
                            egui::vec2(320.0, 45.0)
                        );

                        if ui.add(button).clicked() {

                            self.login();

                        }

                        // ERROR MESSAGE

                        if !self.message.is_empty() {

                            ui.add_space(20.0);

                            ui.colored_label(
                                red,
                                &self.message
                            );

                        }

                        ui.add_space(30.0);

                        ui.label(
                            egui::RichText::new(
                                "LOCAL AUTHENTICATION DEMO"
                            )
                            .size(11.0)
                            .color(egui::Color32::GRAY)
                        );

                        ui.add_space(10.0);

                        ui.label(
                            egui::RichText::new(
                                format!(
                                    "LOGIN ATTEMPTS: {}",
                                    self.login_attempts
                                )
                            )
                            .size(11.0)
                            .color(egui::Color32::GRAY)
                        );

                    }

                    // ==================================
                    // DASHBOARD PAGE
                    // ==================================

                    else {

                        ui.add_space(30.0);

                        ui.heading(
                            egui::RichText::new("ACCESS GRANTED")
                                .size(30.0)
                                .color(green)
                                .strong()
                        );

                        ui.add_space(20.0);

                        ui.label(
                            egui::RichText::new(
                                "WELCOME, ADMINISTRATOR"
                            )
                            .size(20.0)
                            .color(white)
                        );

                        ui.add_space(30.0);

                        // STATUS PANEL

                        egui::Frame::default()
                            .fill(
                                egui::Color32::from_rgb(
                                    20, 40, 50
                                )
                            )
                            .inner_margin(20.0)
                            .corner_radius(8.0)
                            .show(ui, |ui| {

                                ui.label(
                                    egui::RichText::new(
                                        "SYSTEM STATUS"
                                    )
                                    .color(blue)
                                    .strong()
                                );

                                ui.add_space(10.0);

                                ui.colored_label(
                                    green,
                                    "ONLINE"
                                );

                                ui.separator();

                                ui.label(
                                    format!(
                                        "USERNAME: {}",
                                        self.username
                                    )
                                );

                                ui.label(
                                    format!(
                                        "LOGIN ATTEMPTS: {}",
                                        self.login_attempts
                                    )
                                );

                                ui.label(
                                    "ACCESS LEVEL: ADMINISTRATOR"
                                );

                            });

                        ui.add_space(30.0);

                        // LOGOUT BUTTON

                        let logout_button = egui::Button::new(
                            egui::RichText::new("LOGOUT")
                                .color(white)
                                .strong()
                        )
                        .fill(
                            egui::Color32::from_rgb(
                                180, 40, 40
                            )
                        )
                        .min_size(
                            egui::vec2(320.0, 45.0)
                        );

                        if ui.add(logout_button).clicked() {

                            self.logout();

                        }

                    }

                    ui.add_space(35.0);

                    ui.separator();

                    ui.label(
                        egui::RichText::new(
                            "BLUE TEAM SECURITY LAB | RUST GUI"
                        )
                        .size(10.0)
                        .color(egui::Color32::GRAY)
                    );

                });

            });

    }
}

// ======================================
// MAIN
// ======================================

fn main() -> eframe::Result<()> {

    let options = eframe::NativeOptions {

        viewport: egui::ViewportBuilder::default()
            .with_title("Blue Team Security Login")
            .with_inner_size([520.0, 650.0])
            .with_resizable(false),

        ..Default::default()
    };

    eframe::run_native(
        "Blue Team Security",
        options,

        Box::new(|_cc| {
            Ok(Box::new(LoginApp::default()))
        }),
    )

}
