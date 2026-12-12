# wayland-autoclicker

Autoclicker para Linux escrito en Rust. Funciona en **Wayland** y en **X11**, porque no depende del servidor gráfico: crea un ratón virtual con `uinput` a nivel de kernel.

## Instalación

Requiere [Rust](https://rustup.rs/).

```sh
git clone https://github.com/govedev/wayland-autoclicker.git
cd wayland-autoclicker
cargo build --release
# binario en target/release/autoclicker
```

O instalarlo en `~/.cargo/bin`:

```sh
cargo install --path .
```

## Permisos

El programa necesita escribir en `/dev/uinput`. Opciones:

- Ejecutarlo con `sudo` (lo más rápido para probar).
- O dar acceso a tu usuario sin root:

  ```sh
  echo 'KERNEL=="uinput", GROUP="input", MODE="0660"' | sudo tee /etc/udev/rules.d/99-uinput.rules
  sudo usermod -aG input "$USER"
  sudo udevadm control --reload-rules && sudo udevadm trigger
  ```

  Después cierra sesión y vuelve a entrar. Si `/dev/uinput` no existe, carga el módulo con `sudo modprobe uinput`.

## Uso

```sh
autoclicker                     # clic izquierdo, 10 clics/s, empieza en 3 s
autoclicker -c 20 -b right      # clic derecho a 20 clics/s
autoclicker -n 100 -d 5         # 100 clics tras 5 s de espera y sale
autoclicker -p                  # arranca en pausa
```

| Opción | Descripción | Por defecto |
|---|---|---|
| `-c, --cps <N>` | Clics por segundo (máx. 1000) | `10` |
| `-b, --button <left\|right\|middle>` | Botón del ratón | `left` |
| `-d, --delay <S>` | Segundos de espera antes de empezar | `3` |
| `-n, --count <N>` | Número de clics y salir (`0` = infinito) | `0` |
| `-p, --paused` | Arrancar en pausa | — |
| `--hold-ms <MS>` | Milisegundos que se mantiene pulsado cada clic | `5` |

Los clics se hacen donde esté el cursor.

### Pausar, reanudar y salir

```sh
pkill -USR1 autoclicker   # alterna pausa / reanudar
pkill autoclicker         # salir (o Ctrl+C en la terminal)
```

Truco: asigna `pkill -USR1 autoclicker` a un atajo de teclado en tu escritorio (GNOME, KDE, Hyprland, Sway…) para pausar y reanudar con una tecla.

## Licencia

[MIT](LICENSE)
