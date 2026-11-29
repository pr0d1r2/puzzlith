{
  # Dev shell for puzzlith: every tool the gate names, on the four
  # systems paradigm V28 lists. The nixpkgs rev is FOLLOWED from the fleet
  # lock, never spelled here.
  description = "puzzlith -- puzzles, lenses and answers mapped back";

  # hk comes from nix-hk's cache: nixos-26.05 ships no hk.
  nixConfig = {
    extra-substituters = [ "https://pr0d1r2.cachix.org" ];
    extra-trusted-public-keys = [
      "pr0d1r2.cachix.org-1:NfWjbhgAj41byXhCKiaE+av3Vnphm1fTezHXEGsiQIM="
    ];
  };

  # One nixpkgs: nix-hk and pklith follow the same lock.
  inputs = {
    nixpkgs-lock.url = "git+https://github.com/pr0d1r2/nixpkgs-lock?ref=main&shallow=1";
    nixpkgs.follows = "nixpkgs-lock/nixpkgs";
    nix-hk = {
      url = "git+https://github.com/pr0d1r2/nix-hk?ref=main&shallow=1";
      inputs.nixpkgs-lock.follows = "nixpkgs-lock";
    };
    # The spec tools (mth, sherd, itok) and catalog checks.
    pklith = {
      url = "git+https://github.com/pr0d1r2/pklith?ref=main&shallow=1";
      inputs = {
        nixpkgs-lock.follows = "nixpkgs-lock";
        nix-hk.follows = "nix-hk";
      };
    };
    # Renders and checks .github/workflows from `.actlith` (root §C CI).
    actlith = {
      url = "github:pr0d1r2/actlith/v0.2.0";
      inputs = {
        nixpkgs-lock.follows = "nixpkgs-lock";
        nix-hk.follows = "nix-hk";
      };
    };
    # A HOLD: its overlay makes `pkgs.cargo-release` 1.1.6. The channel's
    # 1.1.7 needs rustc 1.97 and the pin ships 1.95. Drop it once the
    # channel's build works (`nix-cargo-release/T2`), as in pklith.
    nix-cargo-release = {
      url = "github:pr0d1r2/nix-cargo-release";
      inputs.nixpkgs-lock.follows = "nixpkgs-lock";
    };
  };

  outputs =
    {
      nixpkgs,
      nix-hk,
      pklith,
      actlith,
      nix-cargo-release,
      ...
    }:
    let
      systems = [
        "aarch64-darwin"
        "x86_64-darwin"
        "aarch64-linux"
        "x86_64-linux"
      ];
      forAll =
        f:
        nixpkgs.lib.genAttrs systems (
          s:
          f (
            (nixpkgs.legacyPackages.${s}.extend nix-hk.overlays.default).extend
              nix-cargo-release.overlays.default
          )
        );
      catalog = pkgs: pklith.legacyPackages.${pkgs.stdenv.hostPlatform.system}.catalog;
    in
    {
      # `nix run github:pr0d1r2/puzzlith -- help`. The gate runs the tests;
      # the package only builds the binary.
      packages = forAll (pkgs: {
        default = pkgs.rustPlatform.buildRustPackage {
          pname = "puzzlith";
          version = (builtins.fromTOML (builtins.readFile ./Cargo.toml)).package.version;
          src = ./.;
          cargoLock.lockFile = ./Cargo.lock;
          doCheck = false;
          meta = {
            description = "Puzzles, lenses and answers mapped back, checked deterministically";
            license = pkgs.lib.licenses.mit;
            mainProgram = "puzzlith";
          };
        };
      });

      devShells = forAll (pkgs: {
        # pklith's consumer shell: hk, pkl, git, pklith and the tools its
        # generated nix/pklith.nix names; it points git at .githooks once
        # hk.pkl exists. The extras are the gate tools pklith does not ship.
        default =
          (pklith.lib.devShell {
            inherit pkgs;
            src = ./.;
            packages = [
              pkgs.rustc
              pkgs.cargo
              pkgs.clippy
              pkgs.rustfmt
              # Coverage floor (root T6); llvm tools wired through the env below.
              pkgs.cargo-llvm-cov
              pkgs.llvmPackages.llvm
              # Licence list (root T7, V13).
              pkgs.cargo-deny
              # Fuzz targets (root T8, V5).
              pkgs.cargo-fuzz
              # Spec tools: format check, federation, token counts.
              (catalog pkgs).microlith
              (catalog pkgs).sherd
              (catalog pkgs).itok
              # Structural search and rewrite with a preview: moves Rust items
              # between files on the syntax tree when a file splits (sherd V50).
              pkgs.ast-grep
              # CI workflows generated from `.actlith`.
              actlith.packages.${pkgs.stdenv.hostPlatform.system}.default
              # The release tail, configured in release.toml.
              pkgs.cargo-release
              # Scripts; inside the shell the macOS python3 stub breaks.
              pkgs.python3
            ];
          }).overrideAttrs
            (_: {
              LLVM_COV = "${pkgs.llvmPackages.llvm}/bin/llvm-cov";
              LLVM_PROFDATA = "${pkgs.llvmPackages.llvm}/bin/llvm-profdata";
            });
      });
    };
}
