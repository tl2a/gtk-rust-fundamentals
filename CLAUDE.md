# CLAUDE.md - GTK Rust Libadwaita Project

## Project Overview

A simple GTK4 desktop application built with Rust and libadwaita, featuring a toggleable sidebar and about section. This is an experimental/demo application that showcases modern GTK4 UI patterns with Blueprint markup.

**Application ID**: `com.example.gtk-rust-libadwaita`

## Architecture

### Build System
- **Cargo**: Rust package manager and build system
- **Blueprint**: UI markup language (`.blp` files) compiled to GTK UI (`.ui` files)
- **GResource**: Embeds compiled UI and icons into the binary

### Directory Structure

```
├── src/
│   ├── main.rs          # Application entry point
│   └── window.rs        # Custom Window implementation (GObject subclass)
├── ui/
│   └── window.blp       # Blueprint UI definition (source)
├── resources/
│   ├── gresource.xml    # GResource manifest
│   ├── ui/
│   │   └── window.ui    # Compiled Blueprint UI (generated)
│   └── icons/           # Application icons
└── build.rs            # Build script - compiles Blueprint files
```

### Key Technologies

- **gtk4** (v0.7): Rust bindings for GTK4
- **libadwaita** (v0.5): Rust bindings for libadwaita (modern GNOME UI widgets)
- **Blueprint**: Declarative UI language that compiles to GTK XML

## Code Patterns

### Window Implementation (GObject Subclass)

The `Window` type in `src/window.rs` uses the GTK4 GObject subclassing pattern:

1. **Public wrapper** (`glib::wrapper!`): Exposes the Window type to Rust
2. **Private implementation** (`mod imp`): Contains the actual GObject subclass
3. **Template binding**: Uses `#[template(resource = "...")]` to load UI from GResource
4. **TemplateChild**: Accesses widgets from the UI template by ID

Key pattern - `#[template_child(id = "split_view")]` binds to widget with `id="split_view"` in the Blueprint file.

### Blueprint UI Pattern

The UI is defined in `ui/window.blp` using Blueprint syntax:
- Uses `Adw.OverlaySplitView` for sidebar layout
- ToggleButton binds to sidebar visibility via `bind sidebar_toggle.active`
- Uses libadwaita widgets: `Adw.ApplicationWindow`, `Adw.OverlaySplitView`

### Build Pipeline

1. `build.rs` runs before compilation
2. Reads all `.blp` files from `ui/` directory
3. Runs `blueprint-compiler` to compile each to `.ui` file in `resources/ui/`
4. Uses `glib-build-tools` to compile GResource XML
5. Result: `compiled.gresource` embedded in binary

## Running the Application

```bash
cargo run
```

The application will:
1. Register compiled GResource
2. Initialize libadwaita
3. Create and present the main window

## Dependencies

### Ubuntu/Debian
```bash
sudo apt install -y build-essential libgtk-4-dev libadwaita-1-dev blueprint-compiler
```

### Fedora
```bash
sudo dnf install -y gtk4-devel libadwaita-devel
```

### Arch Linux
```bash
sudo pacman -S gtk libadwaita blueprint
```

## Important Commands

- `cargo run` - Build and run the application
- `blueprint-compiler compile ui/window.blp --output resources/ui/window.ui` - Manually compile Blueprint
- `cargo build --release` - Build release version