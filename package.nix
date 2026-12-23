{ lib, rustPlatform, pkg-config, curl }:

let
  cargoToml = builtins.fromTOML (builtins.readFile ./Cargo.toml);
in
rustPlatform.buildRustPackage {
  pname = cargoToml.package.name;
  version = cargoToml.package.version;

  src = builtins.path {
    path = ./.;
    name = "source";
    filter = path: type: baseNameOf path != ".git" && baseNameOf path != "target";
  };

  cargoLock.lockFile = ./Cargo.lock;

  nativeBuildInputs = [ pkg-config rustPlatform.bindgenHook ];
  buildInputs = [ curl ];

  meta = {
    license = lib.licenses.agpl3Only;
    mainProgram = "birthcal";
  };
}
