<div align="center">
  <img src="https://user-images.githubusercontent.com/45085843/146658168-a4770cf5-e1b1-40e6-8931-ffc64d3d4936.png">

  <h1>Privaxy</h1>

  <p>
    <strong>Next generation tracker and advertisement blocker</strong>
  </p>
</div>

<div align="center">
<img width="868" alt="dashboard" src="https://user-images.githubusercontent.com/45085843/210057822-f8a1e355-1b4d-4c48-a8c6-d72388e3b648.png">
<img width="912" alt="requests" src="https://user-images.githubusercontent.com/45085843/210057831-6c6b4aac-245c-4964-9d34-bcbd87d00a5f.png">
<img width="912" alt="filters" src="https://user-images.githubusercontent.com/45085843/210057827-9a413c82-77dd-4aaa-a7db-e12f0045608f.png">
<img width="912" alt="exclusions" src="https://user-images.githubusercontent.com/45085843/210057826-88168855-ac3e-4117-9d27-34199c39a7f3.png">
<img width="868" alt="custom_fiters" src="https://user-images.githubusercontent.com/45085843/210057820-d666baa5-4f63-45ca-ad2d-9eca95590100.png">
<img width="666" alt="taskbar" src="https://user-images.githubusercontent.com/45085843/210057833-df002cfd-aecf-4d67-bdd6-225ac3d6b980.png">
</div>

## About

Privaxy is a MITM HTTP(s) proxy that sits in between HTTP(s) talking applications, such as a web browser and HTTP servers, such as those serving websites.

By establishing a two-way tunnel between both ends, Privaxy is able to block network requests based on URL patterns and to inject scripts as well as styles into HTML documents.

Operating at a lower level, Privaxy is both more efficient as well as more streamlined than browser add-on-based blockers. A single instance of Privaxy on a small virtual machine, server or even, on the same computer as the traffic is originating from, can filter thousands of requests per second while requiring a very small amount of memory.

Privaxy is not limited by the browser’s APIs and can operate with any HTTP traffic, not only the traffic flowing from web browsers.

Privaxy is also way more capable than DNS-based blockers as it is able to operate directly on URLs and to inject resources into web pages.

## Features

- Suppport for [Adblock Plus filters](https://adblockplus.org/filter-cheatsheet), such as [easylist](https://easylist.to/).
- Vue.js-based web graphical user interface with a live statistics display and real-time request explorer powered by Server-Sent Events (SSE).
- Support for uBlock origin's `js` syntax.
- Support for uBlock origin's `redirect` syntax.
- Support for uBlock origin's scriptlets.
- Browser and HTTP client agnostic.
- Support for custom filters.
- Support for excluding hosts from the MITM pipeline.
- Support for protocol upgrades, such as with websockets.
- Automatic filter lists updates.
- Very low resource usage.
  - Around 50MB of memory with approximately 320 000 filters enabled.
  - Able to filter thousands of requests per second on a small machine.

## Installation and Usage

Privaxy consists of two main components:
1. **The Core Proxy Server:** Intercepts traffic and applies filtering rules (Listens on port `8100` by default).
2. **The Web UI:** A modern Vue.js application to view statistics and manage configuration (Listens on port `8000` by default).

### Running via Docker (Recommended)

Privaxy is containerized for easy deployment.

1. Build the Docker image:
   ```sh
   docker build -t privaxy .
   ```
2. Run the container:
   ```sh
   docker run -p 8000:8000 -p 8100:8100 privaxy
   ```
3. Access the Web UI in your browser at: `http://localhost:8000`
4. Configure your system or browser to use `http://localhost:8100` as the HTTP/HTTPS proxy.

### Building from Source

If you prefer to run Privaxy natively without Docker:

1. **Build the Vue.js Frontend:**
   ```sh
   cd ui
   npm install
   npm run build
   ```
   This compiles the UI assets into `ui/dist`.

2. **Build and run the Rust Backend:**
   ```sh
   cd ../privaxy
   cargo run --release
   ```
   *Note: The Rust backend embeds the built UI from `ui/dist` inside the binary during compilation using the `include_dir` macro.*

### Local system configuration

1. Install the downloaded CA certificate locally to allow Privaxy to MITM HTTPS traffic.
    - Macos: <https://support.apple.com/guide/keychain-access/add-certificates-to-a-keychain-kyca2431/mac>
    - Linux: `cp privaxy_ca_cert.pem /usr/local/share/ca-certificates/`
2. Configure your local system to pass HTTP/HTTPS traffic through privaxy which listens on localhost:8100.
   - Macos: <https://support.apple.com/guide/mac-help/change-proxy-settings-network-preferences-mac-mchlp2591/mac>
   - Ubuntu (gnome): <https://phoenixnap.com/kb/ubuntu-proxy-settings>
