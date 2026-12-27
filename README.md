# About
[![Rust PR checks](https://github.com/dperezmavro/quoridor-rust/actions/workflows/rust-ci.yaml/badge.svg?branch=master)](https://github.com/dperezmavro/quoridor-rust/actions/workflows/rust-ci.yaml)

This is a small project I have been working on to learn Rust.

quoridor-rust is a small, local, immediate-mode GUI game for the popular board game quoridor.

There is also a webassembly version provided.

# Running

```sh
cargo run                 # native window
make test                 # tests with a tarpaulin coverage report
make run_wasm             # build for wasm32-unknown-unknown and serve bin/wasm/ with basic-http-server
```

The wasm build needs the `wasm32-unknown-unknown` target and `basic-http-server` installed.

# Controls

Left-click a groove between tiles to place a wall for the current player. Left-click a highlighted tile to move the current player's pawn. Players alternate turns; each has 10 walls.

# Screenshots

![main-gui-example-1.png](docs/main-gui-example-1.png)

This is a game against d3:4b.

# AI NPC
You can optionally play this game locally against an AI bot! The default model currently is [d3:4b](https://ollama.com/library/d3) as it is a good balance between resource utilisation and speed.

## Supported models
- d3:4b
- d3:2b
- bonsai-2:9b
- bonsai-2:27b

Pull them with
```
ollama pull bonsai-2:9b
ollama pull bonsai-2:27b
ollama pull d3:2b
ollama pull d3:4b
```

Bonsai is better at this game than d3, but d3 is much faster.

##

Follow the following commands to run this with Ollama:
```
# terminal 1
$ ollama serve

# terminal 2 - this is for prewarming, optional, applies to d3
$ ollama run d3:4b "warmup" --ask "Is this a warmup?" --keepalive 1h

# termina 3 - launch the game
$ cargo run -- --play-against-computer

```

Needless to say, if you have a bigger GPU and are not running this on a laptop, you might be able to try larger models!
