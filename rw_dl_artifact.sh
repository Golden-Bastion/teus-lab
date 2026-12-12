#!/bin/zsh

OWNER="Golden-Bastion"
REPO="teus-lab"
ART_NAME="teus-lab-android-arm64-v8a-rapier-no-shadows"

gh run download -D ~/downloads -R "$OWNER/$REPO" --name "$ART_NAME" && termux-notification -c "Downloaded the artifact" -t "DL Artifact" && exit 0
termux-notification -c "Failed to download artifact" -t "DL Artifact" && exit 1
