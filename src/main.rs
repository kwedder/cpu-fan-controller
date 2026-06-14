use gtk::prelude::*;
use gtk::{Application, ApplicationWindow, Box, Button, ComboBoxText, Label, Orientation, Scale};
use std::fs;
use std::path::Path;
use std::process::Command;
use std::time::Duration;

const PROFILES: [&str; 3] = ["Quiet", "Balanced", "Performance"];
const TEMPS: [u32; 8] = [40, 50, 60, 68, 78, 78, 78, 78];
const MIN_PWM: [u32; 8] = [0, 0, 0, 0, 26, 26, 26, 26];
const MAX_PWM: [u32; 8] = [51, 90, 128, 154, 179, 179, 179, 179];

fn main() {
    let app = Application::builder()
        .application_id("local.cpu_fan_controller")
        .build();

    app.connect_activate(build_ui);
    app.run();
}

fn build_ui(app: &Application) {
    let window = ApplicationWindow::builder()
        .application(app)
        .title("CPU Fan Controller")
        .default_width(560)
        .default_height(380)
        .build();

    let root = Box::builder()
        .orientation(Orientation::Vertical)
        .margin_top(18)
        .margin_bottom(18)
        .margin_start(18)
        .margin_end(18)
        .spacing(12)
        .build();

    let title = Label::builder()
        .label("CPU Fan Controller")
        .css_classes(vec!["title"])
        .build();

    let hint = Label::new(Some(
        "Controls only the ASUS CPU fan curve via asusctl. GPU fan settings are not changed.",
    ));
    hint.set_wrap(true);

    let cpu_temp = Label::new(Some("CPU temp: reading…"));
    let fan_rpm = Label::new(Some("CPU fan RPM: reading…"));
    let profile_label = Label::new(Some("Profile: reading…"));
    let status = Label::new(Some("Ready."));
    status.set_wrap(true);

    let profile = ComboBoxText::new();
    for p in PROFILES {
        profile.append_text(p);
    }
    profile.set_active(Some(0));

    let scale = Scale::with_range(Orientation::Horizontal, 0.0, 100.0, 1.0);
    scale.set_value(25.0);
    scale.set_digits(0);
    scale.set_hexpand(true);

    let scale_label = Label::new(Some("CPU fan aggressiveness: 25%"));
    let scale_label2 = scale_label.clone();
    let scale2 = scale.clone();
    scale.connect_adjust_bounds(move |_, _| {
        scale_label2.set_label(&format!("CPU fan aggressiveness: {:.0}%", scale2.value()));
    });

    let apply_btn = Button::with_label("Apply CPU fan curve");
    let apply_all_btn = Button::with_label("Apply to Quiet/Balanced/Performance");
    let silent_btn = Button::with_label("Silent preset: 0% until 78°C");
    let quiet_btn = Button::with_label("Quiet default preset");
    let disable_btn = Button::with_label("Disable custom CPU fan curve");
    let quiet_profile_btn = Button::with_label("Set active profile to Quiet");

    root.append(&title);
    root.append(&hint);
    root.append(&cpu_temp);
    root.append(&fan_rpm);
    root.append(&profile_label);
    root.append(&profile);
    root.append(&scale);
    root.append(&scale_label);

    let button_box = Box::builder()
        .orientation(Orientation::Vertical)
        .spacing(8)
        .build();
    button_box.append(&apply_btn);
    button_box.append(&apply_all_btn);
    button_box.append(&silent_btn);
    button_box.append(&quiet_btn);
    button_box.append(&disable_btn);
    button_box.append(&quiet_profile_btn);
    root.append(&button_box);
    root.append(&status);

    window.set_child(Some(&root));
    window.present();

    let apply_profile = profile.clone();
    let apply_scale = scale.clone();
    let apply_status = status.clone();
    apply_btn.connect_clicked(move |_| {
        let selected = selected_profile(&apply_profile);
        let data = curve_from_slider(apply_scale.value());
        let msg = apply_cpu_curve(&selected, &data)
            .map(|_| format!("Applied CPU fan curve to {selected}: {data}"))
            .unwrap_or_else(|e| format!("Failed: {e}"));
        apply_status.set_label(&msg);
    });

    let apply_all_status = status.clone();
    apply_all_btn.connect_clicked(move |_| {
        let data = "40c:0%,50c:0%,60c:0%,68c:0%,78c:10%,78c:10%,78c:10%,78c:10%";
        let results: Vec<String> = PROFILES
            .iter()
            .map(|p| match apply_cpu_curve(p, data) {
                Ok(_) => format!("{p}: OK"),
                Err(e) => format!("{p}: {e}"),
            })
            .collect();
        apply_all_status.set_label(&results.join(" | "));
    });

    let silent_profile = profile.clone();
    let silent_status = status.clone();
    silent_btn.connect_clicked(move |_| {
        let selected = selected_profile(&silent_profile);
        let data = "40c:0%,50c:0%,60c:0%,68c:0%,78c:10%,78c:10%,78c:10%,78c:10%";
        let msg = apply_cpu_curve(&selected, data)
            .map(|_| format!("Applied silent CPU preset to {selected}"))
            .unwrap_or_else(|e| format!("Failed: {e}"));
        silent_status.set_label(&msg);
    });

    let quiet_profile = profile.clone();
    let quiet_status = status.clone();
    quiet_btn.connect_clicked(move |_| {
        let selected = selected_profile(&quiet_profile);
        let data = "40c:9%,65c:15%,70c:22%,80c:34%,80c:34%,80c:34%,80c:34%,80c:34%";
        let msg = apply_cpu_curve(&selected, data)
            .map(|_| format!("Applied Quiet CPU default to {selected}"))
            .unwrap_or_else(|e| format!("Failed: {e}"));
        quiet_status.set_label(&msg);
    });

    let disable_profile = profile.clone();
    let disable_status = status.clone();
    disable_btn.connect_clicked(move |_| {
        let selected = selected_profile(&disable_profile);
        let msg = disable_cpu_curve(&selected)
            .map(|_| format!("Disabled custom CPU fan curve for {selected}"))
            .unwrap_or_else(|e| format!("Failed: {e}"));
        disable_status.set_label(&msg);
    });

    let quiet_profile_status = status.clone();
    quiet_profile_btn.connect_clicked(move |_| {
        let msg = run_asusctl(&["profile", "set", "Quiet"])
            .map(|_| "Active profile set to Quiet".to_string())
            .unwrap_or_else(|e| format!("Failed: {e}"));
        quiet_profile_status.set_label(&msg);
    });

    let cpu_temp2 = cpu_temp.clone();
    let fan_rpm2 = fan_rpm.clone();
    let profile_label2 = profile_label.clone();
    glib::timeout_add_local(Duration::from_secs(1), move || {
        cpu_temp2.set_label(&format!(
            "CPU temp: {}",
            read_cpu_temp_c()
                .map(|v| format!("{v}°C"))
                .unwrap_or_else(|| "unknown".to_string())
        ));
        fan_rpm2.set_label(&format!(
            "CPU fan RPM: {}",
            read_asus_fans().unwrap_or_else(|| "unknown".to_string())
        ));
        profile_label2.set_label(&format!(
            "Profile: {}",
            read_active_profile().unwrap_or_else(|| "unknown".to_string())
        ));
        glib::ControlFlow::Continue
    });
}

fn selected_profile(combo: &ComboBoxText) -> String {
    match combo.active() {
        Some(i) => PROFILES[i as usize].to_string(),
        None => "Quiet".to_string(),
    }
}

fn curve_from_slider(value: f64) -> String {
    let t = (value / 100.0).clamp(0.0, 1.0);
    let mut parts = Vec::with_capacity(TEMPS.len());

    for i in 0..TEMPS.len() {
        let pwm = (MIN_PWM[i] as f64 + (MAX_PWM[i] - MIN_PWM[i]) as f64 * t).round() as u32;
        parts.push(format!("{}c:{}%", TEMPS[i], pwm));
    }

    parts.join(",")
}

fn apply_cpu_curve(profile: &str, data: &str) -> Result<(), String> {
    run_asusctl(&[
        "fan-curve",
        "--mod-profile",
        profile,
        "--fan",
        "cpu",
        "--data",
        data,
        "--enable-fan-curve",
        "true",
    ])
    .map(|_| ())
}

fn disable_cpu_curve(profile: &str) -> Result<(), String> {
    run_asusctl(&[
        "fan-curve",
        "--mod-profile",
        profile,
        "--fan",
        "cpu",
        "--enable-fan-curve",
        "false",
    ])
    .map(|_| ())
}

fn run_asusctl(args: &[&str]) -> Result<String, String> {
    let output = Command::new("asusctl")
        .args(args)
        .output()
        .map_err(|e| format!("could not run asusctl: {e}"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
        return Err(if stderr.is_empty() { stdout } else { stderr });
    }

    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

fn read_active_profile() -> Option<String> {
    run_asusctl(&["profile", "get"]).ok().and_then(|out| {
        out.lines()
            .find(|l| l.starts_with("Active profile:"))
            .map(|l| l.replace("Active profile: ", ""))
    })
}

fn read_cpu_temp_c() -> Option<i32> {
    let dir = Path::new("/sys/class/hwmon");
    for entry in fs::read_dir(dir).ok()? {
        let entry = entry.ok()?;
        let name = fs::read_to_string(entry.path().join("name")).ok()?;
        if name.trim() == "coretemp" {
            let raw = fs::read_to_string(entry.path().join("temp1_input")).ok()?;
            return raw.trim().parse::<i32>().ok().map(|v| v / 1000);
        }
    }
    None
}

fn read_asus_fans() -> Option<String> {
    let dir = Path::new("/sys/class/hwmon");
    for entry in fs::read_dir(dir).ok()? {
        let entry = entry.ok()?;
        let name = fs::read_to_string(entry.path().join("name")).ok()?;
        if name.trim() == "asus" {
            let f1 = fs::read_to_string(entry.path().join("fan1_input"))
                .ok()
                .and_then(|v| v.trim().parse::<u32>().ok());
            let f2 = fs::read_to_string(entry.path().join("fan2_input"))
                .ok()
                .and_then(|v| v.trim().parse::<u32>().ok());
            match (f1, f2) {
                (Some(a), Some(b)) => return Some(format!("{a} / {b} RPM")),
                (Some(a), None) => return Some(format!("{a} RPM")),
                (None, Some(b)) => return Some(format!("{b} RPM")),
                (None, None) => return None,
            }
        }
    }
    None
}
