# rust-toolchain.toml's toolchain, for every Rust derivation, the development shell and rustfmt.
{ inputs, pkgs }:
(inputs.rust-overlay.lib.mkRustBin { } pkgs).fromRustupToolchainFile ../rust-toolchain.toml
