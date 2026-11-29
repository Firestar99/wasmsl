{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-26.11";
    utils.url = "github:numtide/flake-utils";
  };

  outputs = { self, nixpkgs, utils }:
    utils.lib.eachDefaultSystem (system:
      let
        pkgs = import nixpkgs { inherit system; };
      in {
        devShell = with pkgs;
          mkShell {
            buildInputs = [
              rustup
              pkg-config
              libudev-zero
              libX11
              libXcursor
              libXi
              libXrandr
              wayland
              spirv-tools
            ];
            LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath([
              libxkbcommon
              vulkan-loader
            ]);
          };
      });
}
