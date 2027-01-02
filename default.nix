# Legacy nix-build entry point. Use the same locked package as nix build.
(builtins.getFlake (toString ./.)).packages.${builtins.currentSystem}.default
