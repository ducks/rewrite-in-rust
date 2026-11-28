{
  description = "Agent skill tree and Rust migration workflow";
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
  outputs = { self, nixpkgs }:
    let
      each = f: nixpkgs.lib.genAttrs [ "x86_64-linux" "aarch64-linux" ]
        (system: f nixpkgs.legacyPackages.${system});
    in {
      packages = each (pkgs: {
        default = pkgs.rustPlatform.buildRustPackage {
          pname = "rewrite-in-rust";
          version = "0.1.0";
          src = pkgs.lib.cleanSource ./.;
          cargoLock.lockFile = ./Cargo.lock;
          nativeCheckInputs = [ pkgs.python3 ];
          postCheck = ''
            python3 scripts/validate-skills.py
          '';
          meta.mainProgram = "rewrite-in-rust";
          meta.license = pkgs.lib.licenses.mit;
        };
      });
      apps = each (pkgs: {
        default = { type = "app"; program = "${self.packages.${pkgs.stdenv.hostPlatform.system}.default}/bin/rewrite-in-rust"; };
      });
      devShells = each (pkgs: {
        default = pkgs.mkShell { packages = with pkgs; [ cargo rustc rustfmt clippy python3 nixfmt ]; };
      });
      formatter = each (pkgs: pkgs.nixfmt);
      checks = each (pkgs: {
        package = self.packages.${pkgs.stdenv.hostPlatform.system}.default;
        lint = self.packages.${pkgs.stdenv.hostPlatform.system}.default.overrideAttrs (old: {
          nativeBuildInputs = (old.nativeBuildInputs or []) ++ [ pkgs.clippy pkgs.rustfmt ];
          checkPhase = ''
            cargo fmt --all -- --check
            cargo clippy --all-targets --offline -- -D warnings
          '';
        });
      });
    };
}
