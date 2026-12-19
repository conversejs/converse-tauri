Converse Tauri
--------------

This is [Converse.js](https://conversejs.org/) (version 14.0.1) in [Tauri](https://tauri.app) connecting to any XMPP
server through [xmpp-proxy](https://github.com/moparisthebest/xmpp-proxy).

It's the first known client to support [QUIC](https://xmpp.org/extensions/xep-0467.html).

To build install Tauri `cargo install --locked tauri-cli --version "^2"`, then run `cargo tauri build`.

If you want to download binaries head over to [Releases](https://github.com/conversejs/converse-tauri/releases).

####  License
MPLv2      - Converse.js files under dist/ excluding libomemo  
GNU/GPLv3  - dist/dist/libomemo.esm.min.js and dist/dist/curve25519_compiled.wasm  
GNU/AGPLv3 - Rust files under src-tauri/ - Check LICENSE.md for details  
