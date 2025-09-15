# GTK Rust Demo with libadwaita

A simple experimental GTK4 application built with Rust and libadwaita, featuring a toggleable sidebar and about section.

## Prerequisites

Before running this application, you need to install the following dependencies:

### Ubuntu/Debian
```bash
sudo apt update
sudo apt install -y \
    build-essential \
    libgtk-4-dev \
    libadwaita-1-dev
```

### Fedora
```bash
sudo dnf install -y \
    gtk4-devel \
    libadwaita-devel
```

### Arch Linux
```bash
sudo pacman -S \
    gtk4 \
    libadwaita
```

## Building and Running

1. Make sure you have Rust installed. If not, install it using [rustup](https://rustup.rs/):
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

2. Clone this repository:
   ```bash
   git clone https://github.com/yourusername/gtk-rust-libadwaita.git
   cd gtk-rust-libadwaita
   ```

3. Build and run the application:
   ```bash
   cargo run
   ```

## Features

- Modern GTK4 with libadwaita widgets and styling
- Toggleable sidebar using the button in the header bar
- Simple about section in the main content area
- Responsive layout that works well on different screen sizes

## License

This project is licensed under the MIT License - see the LICENSE file for details.