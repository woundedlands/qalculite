# Qalculite

A fast, modern Windows calculator powered by [libqalculate](https://github.com/Qalculate/libqalculate), built with Rust and Slint.

Designed for quick sums, scientific expressions, and unit conversions. Results appear as you type. Make the window narrower for a compact keypad.

## Why Qalculite?

A calculator should open before you've finished thinking about what to calculate.

- **Instant startup** — no waiting around to do basic arithmetic. Life is too short to wait over a second for GTK to open a calculator.
- **Modern UI** — a refreshed interface inspired by the familiar and practical layout of [Qalculate! GTK](https://github.com/Qalculate/qalculate-gtk).
- **Ease of use** — powerful scientific calculations and unit conversions without sacrificing the simplicity of an everyday calculator.

<p>
  <img src="docs/screenshots/scientific.png" width="500" alt="Qalculite with the scientific keypad and a speed conversion">
  <img src="docs/screenshots/compact.png" width="300" alt="Qalculite with the compact keypad in dark mode">
</p>

## Startup performance

Qalculite opens in **20.9 ms on average** — approximately **58× faster than Qalculate! GTK** and **12× faster than Qalculate! Qt** in this benchmark.

| Application    |     Average |      Median |         Min |         Max |
| :------------- | ----------: | ----------: | ----------: | ----------: |
| Qalculate! GTK |  1,221.3 ms |  1,227.2 ms |  1,187.2 ms |  1,271.5 ms |
| Qalculate! Qt  |    245.1 ms |    246.1 ms |    238.1 ms |    253.9 ms |
| **Qalculite**  | **20.9 ms** | **16.5 ms** | **15.4 ms** | **31.7 ms** |

_Measured on the same Windows machine using 10 launches per application. Startup time is measured from process launch until the main window is detected, not until the first frame is fully rendered. Results primarily reflect warm startup and may vary across systems._

## How to install

[**Download Qalculite from GitHub Releases**](https://github.com/woundedlands/qalculite/releases)

Run the Windows x64 setup and open **Qalculite** from the Start menu. One installer includes everything and works offline.

[Build from source and contribute](dev.md)
