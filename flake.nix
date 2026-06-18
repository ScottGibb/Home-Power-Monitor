{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    rust-overlay.url = "github:oxalica/rust-overlay";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs = { self, nixpkgs, rust-overlay, flake-utils }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        pkgs = import nixpkgs {
          inherit system;
          overlays = [ rust-overlay.overlays.default ];
        };
      in {
        devShells.default = pkgs.mkShell {
          buildInputs = with pkgs; [
            (rust-bin.fromRustupToolchainFile (self + "/rust-toolchain.toml"))
            pkg-config
            openssl.dev
            libusb1.dev
            # cargo-cross Have to Install outside of Nix as it is not available in Nixpkgs
            fish
          ] ++ lib.optionals stdenv.isLinux [
            libftdi1
          ] ++ lib.optionals stdenv.isDarwin [
            libftdi
          ];

          PKG_CONFIG_PATH = with pkgs; lib.makeSearchPathOutput "dev" "lib/pkgconfig" [
            openssl.dev
            libusb1.dev
          ];

          shellHook = ''
            exec ${pkgs.fish}/bin/fish
          '';
        };
      });
}