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
      inputs.nixpkgs.src = pins.nixpkgs;
      
      shells.default = {
        systems = [ "x86_64-linux" ];

        shell =
          { mkShell, git }:
          mkShell {
            inputsFrom = [ git ];
          };
      };
    };
  }
)
