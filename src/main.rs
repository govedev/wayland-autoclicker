//! Autoclicker para Linux (funciona en Wayland y X11) usando un ratón virtual uinput.
//!
//! Alternar pausa/reanudar:  pkill -USR1 autoclicker
//! Salir:                    Ctrl+C  o  pkill autoclicker

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use clap::{Parser, ValueEnum};
use evdev::uinput::VirtualDeviceBuilder;
use evdev::{AttributeSet, EventType, InputEvent, Key, RelativeAxisType};
use signal_hook::consts::{SIGINT, SIGTERM, SIGUSR1};
use signal_hook::iterator::Signals;

#[derive(Copy, Clone, Debug, ValueEnum)]
enum Button {
    Left,
    Right,
    Middle,
}

impl Button {
    fn key(self) -> Key {
        match self {
            Button::Left => Key::BTN_LEFT,
            Button::Right => Key::BTN_RIGHT,
            Button::Middle => Key::BTN_MIDDLE,
        }
    }
}

/// Autoclicker para Linux (Wayland/X11) vía uinput.
#[derive(Parser, Debug)]
#[command(version, about)]
struct Args {
    /// Clics por segundo
    #[arg(short, long, default_value_t = 10.0)]
    cps: f64,

    /// Botón del ratón
    #[arg(short, long, value_enum, default_value_t = Button::Left)]
    button: Button,

    /// Segundos de espera antes de empezar
    #[arg(short, long, default_value_t = 3)]
    delay: u64,

    /// Número de clics y salir (0 = infinito)
    #[arg(short = 'n', long, default_value_t = 0)]
    count: u64,

    /// Arrancar en pausa (reanudar con: pkill -USR1 autoclicker)
    #[arg(short, long)]
    paused: bool,

    /// Milisegundos que se mantiene pulsado el botón en cada clic
    #[arg(long, default_value_t = 5)]
    hold_ms: u64,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    if !(args.cps > 0.0 && args.cps <= 1000.0) {
        return Err("--cps debe estar entre 0 y 1000".into());
    }

    let interval = Duration::from_secs_f64(1.0 / args.cps);
    let hold = Duration::from_millis(args.hold_ms).min(interval / 2);
    let key = args.button.key();

    // Ratón virtual: botones + ejes relativos para que el compositor lo reconozca como ratón.
    let mut keys = AttributeSet::<Key>::new();
    keys.insert(Key::BTN_LEFT);
    keys.insert(Key::BTN_RIGHT);
    keys.insert(Key::BTN_MIDDLE);
    let mut axes = AttributeSet::<RelativeAxisType>::new();
    axes.insert(RelativeAxisType::REL_X);
    axes.insert(RelativeAxisType::REL_Y);

    let mut device = VirtualDeviceBuilder::new()
        .map_err(|e| format!("no se pudo abrir /dev/uinput: {e} (¿permisos?)"))?
        .name("autoclicker virtual mouse")
        .with_keys(&keys)?
        .with_relative_axes(&axes)?
        .build()?;

    // Estado compartido con el hilo de señales.
    let running = Arc::new(AtomicBool::new(!args.paused));
    let quit = Arc::new(AtomicBool::new(false));
    {
        let running = running.clone();
        let quit = quit.clone();
        let mut signals = Signals::new([SIGUSR1, SIGINT, SIGTERM])?;
        thread::spawn(move || {
            for sig in signals.forever() {
                match sig {
                    SIGUSR1 => {
                        let now = !running.load(Ordering::SeqCst);
                        running.store(now, Ordering::SeqCst);
                        eprintln!("{}", if now { "▶ reanudado" } else { "⏸ en pausa" });
                    }
                    _ => {
                        quit.store(true, Ordering::SeqCst);
                        break;
                    }
                }
            }
        });
    }

    eprintln!(
        "autoclicker: {:?} a {} cps (PID {}). Pausa/reanudar: pkill -USR1 autoclicker · Salir: Ctrl+C",
        args.button,
        args.cps,
        std::process::id()
    );

    // Cuenta atrás (también da tiempo al compositor a detectar el dispositivo).
    for s in (1..=args.delay).rev() {
        if quit.load(Ordering::SeqCst) {
            return Ok(());
        }
        eprintln!("empezando en {s}...");
        thread::sleep(Duration::from_secs(1));
    }
    if args.delay == 0 {
        thread::sleep(Duration::from_millis(500));
    }
    if args.paused {
        eprintln!("⏸ en pausa");
    }

    let press = |dev: &mut evdev::uinput::VirtualDevice, v: i32| {
        dev.emit(&[InputEvent::new(EventType::KEY, key.code(), v)])
    };

    let mut clicks: u64 = 0;
    let mut next = Instant::now();
    while !quit.load(Ordering::SeqCst) {
        if !running.load(Ordering::SeqCst) {
            thread::sleep(Duration::from_millis(20));
            next = Instant::now();
            continue;
        }

        press(&mut device, 1)?;
        thread::sleep(hold);
        press(&mut device, 0)?;
        clicks += 1;

        if args.count > 0 && clicks >= args.count {
            break;
        }

        // Temporización por plazos para evitar deriva.
        next += interval;
        let now = Instant::now();
        if next > now {
            thread::sleep(next - now);
        } else {
            next = now;
        }
    }

    // Asegura que el botón queda suelto al salir.
    let _ = press(&mut device, 0);
    eprintln!("\n{clicks} clics. ¡Adiós!");
    Ok(())
}
