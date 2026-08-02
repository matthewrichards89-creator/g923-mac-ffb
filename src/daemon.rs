// Daemon FFB: telemetría ATS → fuerza en el G923.
//
// Lee configuración de g923.toml, telemetría de shared memory,
// y envía efectos FFB al volante via HID++ con hidapi shared-device.
// Hot-reload: detecta cambios en g923.toml cada 5 segundos.

use g923_mac_ffb::config::{self, ConfigLoader};
use g923_mac_ffb::ffb::ForceFeedback;
use g923_mac_ffb::hidpp::HidppDevice;
use g923_mac_ffb::telemetry::TelemetryReader;
use hidapi::HidApi;
use std::thread::sleep;
use std::time::{Duration, Instant};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("⚙  Daemon FFB G923 v0.1");
    println!();

    // ── Config ───────────────────────────────────────────────────
    let config_path = std::env::args().nth(1);
    let mut loader = ConfigLoader::new(config_path.as_deref());
    println!("✓ Configuración: {}", loader.path_display());

    // Si no existe archivo, generar uno por defecto
    if loader.path_display() == "(defaults)" {
        let default_path = "g923.toml";
        if !std::path::Path::new(default_path).exists() {
            std::fs::write(default_path, config::generate_default_toml())?;
            println!("  → Generado {default_path} con valores por defecto.");
            println!("  → Edítalo para ajustar el FFB. Se recarga automáticamente.");
            // Re-cargar ahora que existe
            loader = ConfigLoader::new(Some(default_path));
        }
    }

    let cfg = &loader.config.ffb;
    println!(
        "  spring: base={} per_kmh={} max={}",
        cfg.spring.base, cfg.spring.per_kmh, cfg.spring.max
    );
    println!(
        "  lateral: gain={} max={} smoothing={}",
        cfg.lateral.gain, cfg.lateral.max, cfg.lateral.smoothing
    );
    println!(
        "  damper: base={} per_kmh={} max={}",
        cfg.damper.base, cfg.damper.per_kmh, cfg.damper.max
    );
    println!();

    // ── Wheel + Telemetría (esperar ambos, en cualquier orden) ──
    println!("   Esperando G923 y telemetría de ATS...");
    let mut api = HidApi::new()?;
    let mut telem;
    let dev;

    // Esperar ambos sin importar el orden
    loop {
        let _ = api.refresh_devices();
        let wheel_ok = HidppDevice::open(&api);
        let telem_ok = TelemetryReader::open();

        match (wheel_ok, telem_ok) {
            (Ok(d), Ok(t)) => {
                dev = d;
                telem = t;
                break;
            }
            (Ok(_), Err(_)) => {
                println!("  ✓ G923 encontrado. Esperando ATS...");
                sleep(Duration::from_secs(3));
            }
            (Err(_), Ok(_)) => {
                println!("  ✓ Telemetría encontrada. Esperando G923...");
                sleep(Duration::from_secs(3));
            }
            (Err(_), Err(_)) => {
                sleep(Duration::from_secs(3));
            }
        }
    }

    let ffb = ForceFeedback::new(&dev)?;
    ffb.reset_all()?;
    println!(
        "✓ G923 FFB conectado (feature_idx={}).",
        ffb.feature_index()
    );
    println!("✓ Telemetría conectada.");
    println!();
    println!("   Maneja en ATS. Ctrl+C para salir.");
    println!("   Edita g923.toml para ajustar — recarga automática cada 5s.");
    println!();

    // ── Estado ───────────────────────────────────────────────────
    let mut spring_slot: Option<u8> = None;
    let mut damper_slot: Option<u8> = None;
    let mut lateral_slot: Option<u8> = None;
    let mut vibration_slot: Option<u8> = None;
    let mut bump_slot: Option<u8> = None;
    let mut last_spring: f32 = 0.0;
    let mut last_damper: f32 = 0.0;
    let mut last_lateral: f32 = 0.0;
    let mut last_vib_mag: f32 = 0.0;
    let mut smoothed_lateral: f32 = 0.0;
    let mut prev_susp: [f32; 4] = [0.0; 4];
    let mut susp_initialized = false;
    let mut bump_cooldown: u32 = 0;
    let mut prev_on_ground = [1u8; 4];
    let mut prev_accel = [0.0f32; 3];
    let mut prev_brake = 0.0f32;
    let mut surface_activity = 0.0f32;
    let mut transient_cooldown = 0u32;
    let mut last_status = Instant::now();
    let mut last_config_check = Instant::now();
    let mut was_paused = true;

    loop {
        let loop_start = Instant::now();

        // ── Hot-reload config cada 5 segundos ────────────────────
        if last_config_check.elapsed() > Duration::from_secs(5) {
            if loader.check_reload() {
                println!(
                    "  ↻ Configuración recargada desde {}",
                    loader.path_display()
                );
            }
            last_config_check = Instant::now();
        }

        let cfg = &loader.config.ffb;
        let loop_period = Duration::from_millis(1000 / cfg.update_hz.max(1) as u64);

        if !telem.has_new_frame() {
            sleep(Duration::from_millis(2));
            continue;
        }

        let t = telem.read();
        let gain = cfg.global_gain;

        // ── Pausa ────────────────────────────────────────────────
        if t.paused != 0 {
            if !was_paused {
                if let Some(s) = spring_slot.take() {
                    let _ = ffb.destroy(s);
                }
                if let Some(s) = damper_slot.take() {
                    let _ = ffb.destroy(s);
                }
                if let Some(s) = lateral_slot.take() {
                    let _ = ffb.destroy(s);
                }
                if let Some(s) = vibration_slot.take() {
                    let _ = ffb.destroy(s);
                }
                if let Some(s) = bump_slot.take() {
                    let _ = ffb.destroy(s);
                }
                last_spring = 0.0;
                last_damper = 0.0;
                last_lateral = 0.0;
                last_vib_mag = 0.0;
                smoothed_lateral = 0.0;
                susp_initialized = false;
                surface_activity = 0.0;
                transient_cooldown = 0;
                was_paused = true;
                println!("  ⏸ pausa");
            }
            sleep(Duration::from_millis(200));
            continue;
        }
        if was_paused {
            println!("  ▶ activo");
            was_paused = false;
        }

        let speed_kmh = t.speed * 3.6;

        // ── Multiplicador de peso ────────────────────────────────
        let weight_mult = if cfg.weight.enabled && t.cargo_mass > 0.0 {
            (1.0 + t.cargo_mass / cfg.weight.reference_mass).min(cfg.weight.max_multiplier)
        } else {
            1.0
        };

        // ── Spring ───────────────────────────────────────────────
        let coeff = (cfg.spring.base + speed_kmh * cfg.spring.per_kmh).min(cfg.spring.max)
            * gain
            * weight_mult;
        if (coeff - last_spring).abs() > cfg.spring.threshold || spring_slot.is_none() {
            if let Ok(s) = ffb.upload_spring(coeff as i16, 0xFFFF) {
                if let Some(old) = spring_slot {
                    let _ = ffb.destroy(old);
                }
                spring_slot = Some(s);
                last_spring = coeff;
            }
        }

        // ── Damper ───────────────────────────────────────────────
        let brake_damper = if cfg.braking.enabled {
            t.brake * cfg.braking.damper_gain
        } else {
            0.0
        };
        let damp = ((cfg.damper.base + speed_kmh * cfg.damper.per_kmh + brake_damper)
            .min(cfg.damper.max)
            * gain) as f32;
        if (damp - last_damper).abs() > cfg.damper.threshold || damper_slot.is_none() {
            if let Ok(s) = ffb.upload_damper(damp as i16, 0xFFFF) {
                if let Some(old) = damper_slot {
                    let _ = ffb.destroy(old);
                }
                damper_slot = Some(s);
                last_damper = damp;
            }
        }

        // ── Lateral ──────────────────────────────────────────────
        let raw = (t.accel_x * cfg.lateral.gain * gain * weight_mult)
            .clamp(-cfg.lateral.max, cfg.lateral.max);
        smoothed_lateral =
            smoothed_lateral * cfg.lateral.smoothing + raw * (1.0 - cfg.lateral.smoothing);
        let lat = smoothed_lateral;

        if (lat - last_lateral).abs() > cfg.lateral.threshold {
            if lat.abs() > cfg.lateral.deadzone {
                if let Ok(s) = ffb.upload_constant(lat as i16, 200) {
                    if let Some(old) = lateral_slot {
                        let _ = ffb.destroy(old);
                    }
                    lateral_slot = Some(s);
                }
            } else if let Some(old) = lateral_slot.take() {
                let _ = ffb.destroy(old);
            }
            last_lateral = lat;
        }

        // ── Vibración del motor ────────────────────────────────────
        let road_texture = if cfg.surface.enabled && speed_kmh > 3.0 {
            ((surface_activity - cfg.surface.texture_threshold).max(0.0) * cfg.surface.texture_gain)
                .min(cfg.surface.texture_max)
        } else {
            0.0
        };
        if (cfg.vibration.enabled && t.rpm > 100.0) || road_texture > 0.0 {
            // Amplitud: idle_amplitude en idle, sube con RPM hasta max_amplitude
            let rpm_ratio = ((t.rpm - 400.0) / 2000.0).clamp(0.0, 1.0);
            let engine_mag = if cfg.vibration.enabled && t.rpm > 100.0 {
                (cfg.vibration.idle_amplitude
                    + rpm_ratio * (cfg.vibration.max_amplitude - cfg.vibration.idle_amplitude))
                    * cfg.vibration.rpm_gain
            } else {
                0.0
            };
            let mut vib_mag = (engine_mag + road_texture) * gain;
            vib_mag = vib_mag.min(cfg.vibration.max_amplitude);

            // Período: simula frecuencia de encendido de 6 cilindros
            // firing_freq = RPM / 40 → period = 40000 / RPM
            let vib_period = if road_texture > engine_mag {
                (32.0 - speed_kmh * 0.12).clamp(14.0, 32.0) as u16
            } else {
                (40000.0 / t.rpm.max(100.0)).clamp(10.0, 100.0) as u16
            };

            if (vib_mag - last_vib_mag).abs() > 200.0 || vibration_slot.is_none() {
                if let Ok(s) = ffb.upload_periodic_sine(vib_mag as i16, vib_period, 0) {
                    if let Some(old) = vibration_slot {
                        let _ = ffb.destroy(old);
                    }
                    vibration_slot = Some(s);
                    last_vib_mag = vib_mag;
                }
            }
        } else if vibration_slot.is_some() {
            if let Some(old) = vibration_slot.take() {
                let _ = ffb.destroy(old);
            }
            last_vib_mag = 0.0;
        }

        // ── Baches por suspensión ─────────────────────────────────
        if cfg.surface.enabled && speed_kmh > 2.0 {
            if !susp_initialized {
                prev_susp = t.susp_deflection;
                susp_initialized = true;
            }

            if bump_cooldown > 0 {
                bump_cooldown -= 1;
            } else {
                // Detectar el mayor delta de suspensión entre las 4 ruedas
                let mut max_delta: f32 = 0.0;
                let mut mean_delta: f32 = 0.0;
                let mut delta_sign: f32 = 1.0;
                for i in 0..4 {
                    let delta = (t.susp_deflection[i] - prev_susp[i]).abs();
                    mean_delta += delta * 0.25;
                    if delta > max_delta {
                        max_delta = delta;
                        // Ruedas izquierdas (0,2) → empuje a izquierda; derechas (1,3) → derecha
                        delta_sign = if i % 2 == 0 { -1.0 } else { 1.0 };
                    }
                }
                surface_activity = surface_activity * 0.75 + mean_delta * 0.25;

                if max_delta > cfg.surface.bump_threshold {
                    let bump_force =
                        (max_delta * 50000.0 * cfg.surface.bump_gain * gain).min(15000.0);
                    let force = (bump_force * delta_sign) as i16;
                    let dur = cfg.surface.bump_duration_ms;

                    if let Ok(s) = ffb.upload_constant_envelope(
                        force,
                        dur + 50,
                        255, // attack: arranque fuerte
                        20,  // attack rápido (20ms)
                        0,   // fade a cero
                        dur, // fade = duración del bache
                    ) {
                        if let Some(old) = bump_slot {
                            let _ = ffb.destroy(old);
                        }
                        bump_slot = Some(s);
                    }
                    // Cooldown: no mandar otro bache por unos frames
                    bump_cooldown = 3;
                }
            }
            prev_susp = t.susp_deflection;
        }

        // ── Aterrizajes, choques y frenada (un único slot transitorio) ──
        if transient_cooldown > 0 {
            transient_cooldown -= 1;
        }
        let landed_wheels = (0..4)
            .filter(|&i| prev_on_ground[i] == 0 && t.on_ground[i] != 0)
            .count() as f32;
        let accel_jerk_x = t.accel_x - prev_accel[0];
        let accel_jerk_z = t.accel_z - prev_accel[2];
        let planar_jerk = (accel_jerk_x * accel_jerk_x + accel_jerk_z * accel_jerk_z).sqrt();
        let brake_step = (t.brake - prev_brake).max(0.0);

        if transient_cooldown == 0 {
            let (force, duration) = if cfg.impacts.enabled && landed_wheels > 0.0 && speed_kmh > 2.0
            {
                (
                    (landed_wheels * cfg.impacts.landing_gain).min(cfg.impacts.landing_max) * gain,
                    130,
                )
            } else if cfg.collisions.enabled
                && planar_jerk > cfg.collisions.jerk_threshold
                && speed_kmh > 3.0
            {
                let sign = if accel_jerk_x.abs() > 0.15 {
                    accel_jerk_x.signum()
                } else {
                    1.0
                };
                (
                    ((planar_jerk - cfg.collisions.jerk_threshold) * cfg.collisions.gain)
                        .min(cfg.collisions.max)
                        * sign
                        * gain,
                    160,
                )
            } else if cfg.braking.enabled && brake_step > 0.18 && speed_kmh > 5.0 {
                (cfg.braking.pulse_gain * brake_step * gain, 90)
            } else {
                (0.0, 0)
            };

            if force.abs() >= 250.0 {
                if let Ok(s) =
                    ffb.upload_constant_envelope(force as i16, duration + 40, 255, 10, 0, duration)
                {
                    if let Some(old) = bump_slot {
                        let _ = ffb.destroy(old);
                    }
                    bump_slot = Some(s);
                    transient_cooldown = 4;
                }
            }
        }
        prev_on_ground = t.on_ground;
        prev_accel = [t.accel_x, t.accel_y, t.accel_z];
        prev_brake = t.brake;

        // ── Status ───────────────────────────────────────────────
        if last_status.elapsed() > Duration::from_secs(3) {
            println!(
                "  {:>6.1} km/h | {:>5.0} rpm | spr {:>5} | lat {:>+6} | carga {:>5.0}kg x{:.1}",
                speed_kmh, t.rpm, coeff as i16, lat as i16, t.cargo_mass, weight_mult,
            );
            last_status = Instant::now();
        }

        // ── Rate limit ───────────────────────────────────────────
        let elapsed = loop_start.elapsed();
        if elapsed < loop_period {
            sleep(loop_period - elapsed);
        }
    }
}
