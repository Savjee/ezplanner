{
  description = "EZPlanner development environment (Laravel for Rust + Inertia)";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";

  outputs = { nixpkgs, ... }:
    let
      systems = [ "aarch64-darwin" "x86_64-darwin" "aarch64-linux" "x86_64-linux" ];
      forAllSystems = f: nixpkgs.lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});

      # The Laravel CLI (`laravel dev`, `laravel migrate`, ...) ships as prebuilt binaries...
      laravelCliVersion = "0.3.1";
      laravelCliTargets = {
        aarch64-darwin = { target = "aarch64-apple-darwin"; sha256 = "e3bda1bebead70545e98faee30c847ab0515769438e246e806d2418b95b620ad"; };
        x86_64-darwin = { target = "x86_64-apple-darwin"; sha256 = "7711408d85fad1e1aa41e71343aa3657570bdc61e0f0531c92de016f6cc40129"; };
        aarch64-linux = { target = "aarch64-unknown-linux-gnu"; sha256 = "75852e7f6431335bdf19894253fe5435a1c2514a1fedde516b2229ef6220d000"; };
        x86_64-linux = { target = "x86_64-unknown-linux-gnu"; sha256 = "0e89b3d0ebbe06eaa7f12bdf9707a900b2e188a697978ee83736b0cfd0a5bad4"; };
      };

      laravelCli = pkgs:
        let platform = laravelCliTargets.${pkgs.stdenv.hostPlatform.system};
        in pkgs.stdenv.mkDerivation {
          pname = "laravel-cli";
          version = laravelCliVersion;
          src = pkgs.fetchurl {
            url = "https://github.com/laravel/cli-releases/releases/download/v${laravelCliVersion}/laravel-cli-${platform.target}.tar.xz";
            inherit (platform) sha256;
          };
          nativeBuildInputs = pkgs.lib.optionals pkgs.stdenv.isLinux [ pkgs.autoPatchelfHook ];
          buildInputs = pkgs.lib.optionals pkgs.stdenv.isLinux [ pkgs.stdenv.cc.cc.lib ];
          installPhase = "install -Dm755 laravel $out/bin/laravel";
        };
    in
    {
      devShells = forAllSystems (pkgs: {
        default = pkgs.mkShell {
          packages = [
            pkgs.cargo
            pkgs.rustc
            pkgs.rustfmt
            pkgs.clippy
            pkgs.rust-analyzer
            pkgs.nodejs_24
            pkgs.sqlite
            (laravelCli pkgs)
          ];

          RUST_SRC_PATH = "${pkgs.rustPlatform.rustLibSrc}";
        };
      });
    };
}
