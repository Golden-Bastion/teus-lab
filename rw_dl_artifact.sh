#!/bin/zsh

OWNER="Golden-Bastion"
REPO="teus-lab"

gh run download -D ~/downloads -R "$OWNER/$REPO" && termux-notification -c "Downloaded the artifact" -t "DL Artifact" && exit 0
termux-notification -c "Failed to download artifact" -t "DL Artifact" && exit 1
