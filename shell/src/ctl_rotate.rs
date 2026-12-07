//! Auto-rotate: the accelerometer (Kionix KX022 on the Lumia 735, through
//! IIO) says how the phone is held, the backend turns the screen and the
//! interface turns into place with an animation.
//!
//! Apps, the home and the shade turn; the lock screen stays upright.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use crate::controller::{remember, shared, ui_handle};
use crate::{AppWindow, Shell, Sys};
use slint::ComponentHandle;

/// Wanted rotation from the sensor, degrees (0, 90, 270)
static WANTED: AtomicU32 = AtomicU32::new(0);
static RUNNING: AtomicBool = AtomicBool::new(false);
static SCREEN_ON: AtomicBool = AtomicBool::new(true);

thread_local! {
    static NOW: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
    static TIMER: std::cell::RefCell<Option<slint::Timer>> = const { std::cell::RefCell::new(None) };
}

fn accel_dir() -> Option<std::path::PathBuf> {
    std::fs::read_dir("/sys/bus/iio/devices").ok()?.flatten().map(|e| e.path()).find(|p| p.join("in_accel_x_raw").exists())
}

fn read(dir: &std::path::Path, axis: &str) -> Option<f32> {
    std::fs::read_to_string(dir.join(format!("in_accel_{axis}_raw"))).ok()?.trim().parse().ok()
}

/// "a, b, c; d, e, f; g, h, i" from in_mount_matrix (identity when missing)
fn mount_matrix(dir: &std::path::Path) -> [[f32; 3]; 3] {
    let id = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let Ok(t) = std::fs::read_to_string(dir.join("in_mount_matrix")) else { return id };
    let v: Vec<f32> = t.split(|c| c == ',' || c == ';').filter_map(|x| x.trim().parse().ok()).collect();
    if v.len() != 9 {
        return id;
    }
    [[v[0], v[1], v[2]], [v[3], v[4], v[5]], [v[6], v[7], v[8]]]
}

/// How the phone is held, from one reading: None when flat or unsure
fn orientation(x: f32, y: f32, z: f32) -> Option<u32> {
    let (ax, ay) = (x.abs(), y.abs());
    // flat on the table: nothing to decide
    if ax.max(ay) < z.abs() * 0.55 {
        return None;
    }
    if ax > ay * 1.6 {
        // left and right were swapped on the Lumia 735: x > 0 is the top to the left
        return Some(if x > 0.0 { 270 } else { 90 });
    }
    if ay > ax * 1.6 {
        // upside down stays upright, like Android
        return Some(0);
    }
    None
}

static LIGHT_MILLI_LUX: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(-1);
static SENSOR_PID: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// Latest ambient light reading (lux) reported by iio-sensor-proxy, if active
pub fn sensor_proxy_lux() -> Option<f32> {
    let v = LIGHT_MILLI_LUX.load(Ordering::Relaxed);
    (v >= 0).then(|| v as f32 / 1000.0)
}

fn orient_to_deg(s: &str) -> Option<u32> {
    match s.trim() {
        "normal" => Some(0),
        "right-up" => Some(90),
        "left-up" => Some(270),
        "bottom-up" => Some(0),
        _ => None,
    }
}

fn run_sensor_proxy() {
    use std::io::BufRead;
    use std::os::unix::process::CommandExt;
    use std::process::{Command, Stdio};
    if !std::path::Path::new("/usr/bin/monitor-sensor").exists() {
        eprintln!("rotate: no accelerometer");
        RUNNING.store(false, Ordering::SeqCst);
        return;
    }
    let mut cmd = if std::path::Path::new("/usr/bin/python3").exists() {
        let mut c = Command::new("/usr/bin/python3");
        c.args(["-u", "-c", "import pty; pty.spawn(['monitor-sensor','--accel','--light'])"]);
        c
    } else {
        let mut c = Command::new("monitor-sensor");
        c.args(["--accel", "--light"]);
        c
    };
    cmd.process_group(0);
    let Ok(mut child) = cmd.stdout(Stdio::piped()).stderr(Stdio::null()).spawn() else {
        RUNNING.store(false, Ordering::SeqCst);
        return;
    };
    let pid = child.id();
    SENSOR_PID.store(pid, Ordering::Relaxed);
    eprintln!("rotate: using iio-sensor-proxy (pid {pid})");
    if let Some(stdout) = child.stdout.take() {
        for line in std::io::BufReader::new(stdout).lines().map_while(Result::ok) {
            if !RUNNING.load(Ordering::SeqCst) {
                break;
            }
            if let Some(rest) = line.split("Accelerometer orientation changed:").nth(1) {
                if let Some(d) = orient_to_deg(rest) {
                    WANTED.store(d, Ordering::Relaxed);
                }
            } else if let Some(rest) = line.split("Has accelerometer (orientation:").nth(1) {
                if let Some(o) = rest.split([',', ')']).next().and_then(orient_to_deg) {
                    WANTED.store(o, Ordering::Relaxed);
                }
            } else if let Some(rest) = line.split("Light changed:").nth(1).or_else(|| line.split("Has ambient light sensor (value:").nth(1)) {
                if let Some(v) = rest.trim().split([',', ' ', ')']).next().and_then(|n| n.parse::<f32>().ok()) {
                    LIGHT_MILLI_LUX.store((v.max(0.0) * 1000.0) as i32, Ordering::Relaxed);
                }
            }
        }
    }
    SENSOR_PID.store(0, Ordering::Relaxed);
    let _ = Command::new("kill").args(["-TERM", &format!("-{pid}")]).status();
    let _ = child.kill();
    let _ = child.wait();
    RUNNING.store(false, Ordering::SeqCst);
}

/// Sensor thread: reads 5 times a second while auto-rotate is on and the
/// screen is on; the same answer three times in a row counts
fn start_sensor() {
    // no sensor (and no threads) in the browser demo
    if cfg!(target_arch = "wasm32") {
        return;
    }
    if RUNNING.swap(true, Ordering::SeqCst) {
        return;
    }
    std::thread::spawn(|| {
        // the driver is a module: at boot it can show up after the shell
        let mut tries = 0;
        let dir = loop {
            if let Some(d) = accel_dir() {
                break Some(d);
            }
            tries += 1;
            if tries > 3 || !RUNNING.load(Ordering::SeqCst) {
                break None;
            }
            std::thread::sleep(std::time::Duration::from_secs(1));
        };
        let Some(dir) = dir else {
            if RUNNING.load(Ordering::SeqCst) {
                run_sensor_proxy();
            }
            return;
        };
        let m = mount_matrix(&dir);
        eprintln!("rotate: accelerometer at {}, mount {:?}", dir.display(), m);
        let (mut last, mut same) = (None, 0);
        let mut logged = 0;
        while RUNNING.load(Ordering::SeqCst) {
            std::thread::sleep(std::time::Duration::from_millis(200));
            if !SCREEN_ON.load(Ordering::Relaxed) {
                continue;
            }
            let (Some(rx), Some(ry), Some(rz)) = (read(&dir, "x"), read(&dir, "y"), read(&dir, "z")) else { continue };
            // the chip sits turned on the board: the device tree's mount
            // matrix brings its axes to the phone's
            let x = m[0][0] * rx + m[0][1] * ry + m[0][2] * rz;
            let y = m[1][0] * rx + m[1][1] * ry + m[1][2] * rz;
            let z = m[2][0] * rx + m[2][1] * ry + m[2][2] * rz;
            let o = orientation(x, y, z);
            if logged < 5 && o.is_some() && o != last {
                eprintln!("rotate: x {x} y {y} z {z} -> {o:?}");
                logged += 1;
            }
            if o.is_some() && o == last {
                same += 1;
            } else {
                same = 0;
            }
            last = o;
            if let (Some(o), true) = (o, same >= 2) {
                WANTED.store(o, Ordering::Relaxed);
            }
        }
    });
}

fn stop_sensor() {
    RUNNING.store(false, Ordering::SeqCst);
    let pid = SENSOR_PID.swap(0, Ordering::Relaxed);
    if pid != 0 {
        let _ = std::process::Command::new("kill").arg(pid.to_string()).status();
    }
    WANTED.store(0, Ordering::Relaxed);
}

/// Turn the screen to `deg` with the animation
fn turn(ui: &AppWindow, deg: u32) {
    let from = NOW.with(|n| n.replace(deg));
    if from == deg {
        return;
    }
    let mut delta = deg as i32 - from as i32;
    if delta > 180 {
        delta -= 360;
    }
    if delta < -180 {
        delta += 360;
    }
    #[cfg(feature = "device")]
    i_slint_backend_linuxkms::set_runtime_rotation(deg);
    let sh = ui.global::<Shell>();
    sh.set_landscape(deg == 90 || deg == 270);
    // the new layout starts turned back to where the old one was, smaller
    // so it fits, then turns into place
    let anim = !ui.global::<crate::Theme>().get_lite();
    if anim {
        // while it turns the interface is drawn once into a layer and only
        // that picture is turned: smooth on a slow GPU
        sh.set_rotating(true);
        sh.set_rot_snap(true);
        sh.set_rot_from(-delta as f32);
        let sz = ui.window().size().to_logical(ui.window().scale_factor());
        let aspect = if sz.height > 0.0 && sz.width > 0.0 { (sz.width / sz.height).min(sz.height / sz.width) } else { 360.0 / 640.0 };
        sh.set_rot_scale(if delta.abs() == 90 { aspect } else { 1.0 });
        let w = ui.as_weak();
        slint::Timer::single_shot(std::time::Duration::from_millis(24), move || {
            if let Some(ui) = w.upgrade() {
                let sh = ui.global::<Shell>();
                sh.set_rot_snap(false);
                sh.set_rot_from(0.0);
                sh.set_rot_scale(1.0);
            }
        });
        let w = ui.as_weak();
        slint::Timer::single_shot(std::time::Duration::from_millis(420), move || {
            if let Some(ui) = w.upgrade() {
                ui.global::<Shell>().set_rotating(false);
            }
        });
    }
    ui.window().request_redraw();
    eprintln!("rotate: screen at {deg}°");
}

/// Everything turns with auto-rotate on: apps, home, shade and the lock
/// screen (tablets live on their side). Detox stays upright
fn allowed(ui: &AppWindow) -> bool {
    let sh = ui.global::<Shell>();
    !sh.get_screen_off() && !ui.global::<crate::DetoxG>().get_active()
        && matches!(sh.get_screen(), crate::ScreenId::Home | crate::ScreenId::Lock | crate::ScreenId::Switcher)
}

/// Turned by hand (the viewers' rotate button): wins over the sensor until
/// the app closes. u32::MAX = not set
static MANUAL: AtomicU32 = AtomicU32::new(u32::MAX);

/// Called often on the UI thread: follow the sensor when allowed
fn tick() {
    let Some(ui) = ui_handle() else { return };
    let on = ui.global::<Sys>().get_auto_rotate();
    SCREEN_ON.store(!ui.global::<Shell>().get_screen_off(), Ordering::Relaxed);
    let ok = allowed(&ui);
    let manual = MANUAL.load(Ordering::Relaxed);
    if manual != u32::MAX && !ok {
        // the app closed: upright again, the hand turn is over
        MANUAL.store(u32::MAX, Ordering::Relaxed);
        if !on {
            TIMER.with(|t| *t.borrow_mut() = None);
        }
    }
    let want = if !ok { 0 } else if manual != u32::MAX { manual } else if on { WANTED.load(Ordering::Relaxed) } else { 0 };
    turn(&ui, want);
}

/// The rotate button: portrait to landscape and back, whatever the sensor says
pub fn rotate_by_hand(ui: &AppWindow) {
    let now = NOW.with(|n| n.get());
    let next = if now == 0 { 90 } else { 0 };
    MANUAL.store(next, Ordering::Relaxed);
    turn(ui, next);
    // the tick that ends it when the app closes, also with auto-rotate off
    TIMER.with(|t| {
        let mut t = t.borrow_mut();
        if t.is_none() {
            let timer = slint::Timer::default();
            timer.start(slint::TimerMode::Repeated, std::time::Duration::from_millis(150), tick);
            *t = Some(timer);
        }
    });
}

/// Switch auto-rotate on or off (quick settings tile, Display settings)
pub fn set(ui: &AppWindow, on: bool) {
    ui.global::<Sys>().set_auto_rotate(on);
    remember("autorotate", if on { "1" } else { "0" }.into());
    apply(ui, on);
    if let Some(st) = shared() {
        if let Ok(s) = st.try_borrow() {
            crate::controller::push_toggles(ui, &s);
        }
    }
}

/// At start and on change: the sensor runs only while auto-rotate is on
pub fn apply(ui: &AppWindow, on: bool) {
    if on {
        start_sensor();
    } else {
        stop_sensor();
    }
    TIMER.with(|t| {
        let mut t = t.borrow_mut();
        if on {
            let timer = slint::Timer::default();
            timer.start(slint::TimerMode::Repeated, std::time::Duration::from_millis(150), tick);
            *t = Some(timer);
        } else {
            *t = None;
        }
    });
    if !on {
        turn(ui, 0);
    }
}
