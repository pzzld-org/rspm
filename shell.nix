# Legacy nix-shell entry point. Use the same tools as nix develop.
(builtins.getFlake (toString ./.)).devShells.${builtins.currentSystem}.default
