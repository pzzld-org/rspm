{
  description = "rspm, an unofficial Rust SDK for Polymarket and Polymarket US";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/d4f25a3e562008648d45bcf2d70bcc7422cad84e";

  outputs =
    { self, nixpkgs }:
    let
      forSystems = nixpkgs.lib.genAttrs [
        "x86_64-linux"
        "aarch64-linux"
        "x86_64-darwin"
        "aarch64-darwin"
      ];
      manifest = builtins.fromTOML (builtins.readFile ./Cargo.toml);
    in
    {
      packages = forSystems (
        system:
        let
          pkgs = nixpkgs.legacyPackages.${system};
        in
        {
          default = pkgs.rustPlatform.buildRustPackage {
            pname = "rspm";
            version = manifest.workspace.package.version;
            src = self;
            cargoLock.lockFile = ./Cargo.lock;
            nativeBuildInputs = [
              pkgs.pkg-config
              pkgs.cmake
            ];
            buildInputs = [ pkgs.openssl ];
            # aws-lc-sys ships the TLS implementation used by this lockfile.
            dontCargoUseSystemLibs = true;
            # Build the library without test-only transport overrides.
            buildNoDefaultFeatures = true;
            buildFeatures = [ "us" ];
            checkNoDefaultFeatures = true;
            checkFeatures = [
              "us"
              "test-utils"
            ];
            # reqwest loads native roots when constructing a client, even for loopback tests.
            preCheck = ''
              export SSL_CERT_FILE=${pkgs.cacert}/etc/ssl/certs/ca-bundle.crt
              test -s "$SSL_CERT_FILE"
            '';
            cargoTestFlags = [
              "--lib"
              "--test"
              "us_e2e"
            ];
            # Cargo consumers need the manifest, sources and workspace path dependency.
            installPhase = ''
              runHook preInstall
              mkdir -p "$out/share/rspm"
              cp -R Cargo.toml Cargo.lock LICENSE README.md crates patches "$out/share/rspm/"
              runHook postInstall
            '';
          };
        }
      );
      checks = forSystems (system: {
        inherit (self.packages.${system}) default;
      });
      devShells = forSystems (
        system:
        let
          pkgs = nixpkgs.legacyPackages.${system};
        in
        {
          default = pkgs.mkShell {
            # The pinned stable compiler cannot consume nightly checksum flags.
            shellHook = ''
              unset CARGO_BUILD_FINGERPRINT CARGO_UNSTABLE_CHECKSUM_FRESHNESS
            '';
            packages = with pkgs; [
              cargo
              rustc
              rustfmt
              clippy
              cargo-nextest
              pkg-config
              cmake
              openssl
              actionlint
              nixfmt
            ];
          };
        }
      );
    };
}
