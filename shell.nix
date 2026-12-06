{ pkgs ? import <nixpkgs> { } }:

let
  runtimeLibraries = with pkgs; [
    alsa-lib
    libx11
    libxi
    libxcursor
    libxrandr
    wayland
    libxkbcommon
    libglvnd
  ];
in
pkgs.mkShell {
  packages = with pkgs; [
    cargo
    pkg-config
    rustc
  ];

  buildInputs = runtimeLibraries;
  LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath runtimeLibraries;
}
