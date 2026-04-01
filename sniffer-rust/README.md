# WebMedia Sniffer (Rust Version)

This is a high-performance, stable, and efficient Windows desktop application built with **Rust** and **Tauri**.

## Why Rust?
- **Efficiency**: Uses significantly less RAM than Python (approx. 30-50MB idle).
- **Stability**: Compiled Rust code is extremely robust and memory-safe.
- **Portability**: Compiles to a single, small `.exe` with no background residue.
- **Modern UI**: Uses React + TypeScript for a smooth, responsive interface.

## Prerequisites
- **Rust**: Already installed in your system.
- **Node.js**: Already installed in your system.
- **WebView2**: Standard on Windows 10/11.

## How to Run (Development)
1. Open a terminal in this directory.
2. Run the following command:
   ```bash
   npm run tauri dev
   ```

## How to Build (Production EXE)
To create a single standalone `.exe` file:
```bash
npm run tauri build
```
The output `.exe` will be located in `src-tauri/target/release/bundle/msi/`.

## Project Structure
- `src-tauri/`: The Rust backend logic (AList sniffing, system integration).
- `src/`: The React frontend (UI components, styling).
