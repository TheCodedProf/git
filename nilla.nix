# SPDX-FileCopyrightText: 2025 FreshlyBakedCake
#
# SPDX-License-Identifier: MIT

let
  pins = import ./npins;

  nilla = import pins.nilla;
in
nilla.create (
  { config, lib }:
  {
    config = {
      inputs.nixpkgs = {
        src = pins.nixpkgs;
        settings.overlays = [ config.inputs.fenix.result.overlays.default ];
      };

      inputs.fenix.src = pins.fenix;
      
      shells.default = {
        systems = [ "x86_64-linux" ];

        shell =
          { mkShell, git, fenix, bacon }:
          mkShell {
            inputsFrom = [ git ];
            packages = [
              (fenix.complete.withComponents [
                "cargo"
                "clippy"
                "rust-src"
                "rustc"
                "rustfmt"
                "rust-analyzer"
              ])
              bacon
            ];
          };
      };
    };
  }
)
