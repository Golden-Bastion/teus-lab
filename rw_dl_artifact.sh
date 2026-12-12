#!/bin/zsh
zparseopts -D -E -- d=flag_d -default=flag_d

DEFAULT=0
(( $#flag_d )) && DEFAULT=1

OWNER="Golden-Bastion"
REPO="teus-lab"
ART_NAME="teus-lab-android-arm64-v8a-rapier-no-shadows"

if [[ "$DEFAULT" -eq 1 ]]; then
    gh run download -D ~/downloads -R "$OWNER/$REPO" --name "$ART_NAME" && termux-notification -c "Downloaded the artifact" -t "DL Artifact" && exit 0
else
    gh run download -D ~/downloads -R "$OWNER/$REPO" && termux-notification -c "Downloaded the artifact" -t "DL Artifact" && exit 0
fi
termux-notification -c "Failed to download artifact" -t "DL Artifact" && exit 1
