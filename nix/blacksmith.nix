{
  lib,
  stdenvNoCC,
  fetchurl,
  makeWrapper,
  writeShellScriptBin,
  openssh,
  rsync,
}:
let
  version = "0.7.54";
  syncGit = writeShellScriptBin "git" ''
    if [[ -v DUPIN_GIT_HOME ]]; then export HOME="$DUPIN_GIT_HOME"; else unset HOME; fi
    export PATH="$DUPIN_GIT_PATH"
    unset DUPIN_GIT_HOME DUPIN_GIT_PATH
    exec git "$@"
  '';
in
stdenvNoCC.mkDerivation {
  pname = "blacksmith";
  inherit version;

  src = fetchurl {
    url = "https://clireleases.blacksmith.sh/cli/v${version}/darwin/arm64/blacksmith";
    sha256 = "384e2275afc3336c0484014d0f46c4b5621828b3e0c5371db951a9bf8b207233";
  };

  dontUnpack = true;
  nativeBuildInputs = [ makeWrapper ];

  installPhase = ''
    runHook preInstall
    install -Dm755 $src $out/libexec/blacksmith
    makeWrapper $out/libexec/blacksmith $out/bin/blacksmith \
      --set BLACKSMITH_DISABLE_AUTO_UPDATE 1 \
      --run 'state_home="''${HOME:+$HOME/.local/state}"' \
      --run 'if [[ ''${XDG_STATE_HOME:-} == /* ]]; then state_home=$XDG_STATE_HOME; fi' \
      --run 'profile="$state_home/dupin"' \
      --run 'if [[ $state_home == /* && ''${HOME-} != "$profile" && -d "$profile/.blacksmith" && -O "$profile/.blacksmith" ]]; then
        if [[ -v HOME ]]; then export DUPIN_GIT_HOME="$HOME"; else unset DUPIN_GIT_HOME; fi
        export DUPIN_GIT_PATH="$PATH"
        export HOME="$profile" PATH="${syncGit}/bin:$PATH"
      fi' \
      --prefix PATH : ${
        lib.makeBinPath [
          openssh
          rsync
        ]
      }
    runHook postInstall
  '';

  meta = {
    description = "Blacksmith CLI for testboxes";
    homepage = "https://docs.blacksmith.sh";
    mainProgram = "blacksmith";
    platforms = [ "aarch64-darwin" ];
    sourceProvenance = [ lib.sourceTypes.binaryNativeCode ];
  };
}
