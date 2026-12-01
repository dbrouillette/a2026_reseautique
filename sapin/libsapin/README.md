# libsapin

> ⚠️ **Avertissement : l'utilisation de cette bibliothèque est à vos risques et périls.** Elle est fournie telle quelle, sans aucune garantie. L'auteur et l'enseignant ne peuvent être tenus responsables des dommages au matériel (Raspberry Pi, ruban de DEL, alimentation), des pertes de données ou de tout autre problème découlant de son utilisation.

Rust starter library for controlling WS2812B lights from a Raspberry Pi. It sends
complete strip frames on SPI0 MOSI. The optional TCP feature lets students drive
the same strip from a network client.

- [Installation et interface Python](docs/python.md)
- [TCP framing and classroom build instructions](docs/tcp.md)

## Rust quick start

Enable SPI on Raspberry Pi OS, then run `cargo build`. The
[hardware guide](docs/python.md#branchement-et-installation) shows the wiring.
Use one controller for the strip. Indices start at zero, and colors are
`[red, green, blue]` with each channel in `0..=255`.

```rust
use libsapin::{LightStrip, Step};

fn main() -> Result<(), libsapin::Error> {
    let strip = LightStrip::new(8)?;
    strip.turn_on(0, [32, 0, 0])?;
    strip.turn_off(0)?;
    strip.turn_all_on([0, 0, 16])?;
    strip.turn_all_off()?;
    strip.play_sequence(vec![
        Step { index: 2, color: Some([32, 0, 0]), delay_ms: 200 },
        Step { index: 2, color: None, delay_ms: 0 },
    ])?;
    Ok(())
}
```

A sequence waits through its final step. A valid concurrent command interrupts
it and acts on the current light state. The interrupted call returns
`Error::SequenceInterrupted`. The last displayed state persists after the call
returns and after the controller is dropped.

Run `cargo test` for the hardware-independent tests. The TCP guide includes the
command for testing the optional feature.

## Licence

Copyright (C) 2026 Bastien Fortier

Ce programme est un logiciel libre : vous pouvez le redistribuer et/ou le modifier selon les termes de la GNU General Public License publiée par la Free Software Foundation, soit la version 3 de la licence, soit (à votre choix) toute version ultérieure. Ce programme est distribué dans l'espoir qu'il sera utile, mais SANS AUCUNE GARANTIE. Voir le fichier [LICENSE](LICENSE) pour le texte complet.
