#!/bin/bash
# Double-click on a Mac with VirtualBox: sets up the "Zcenery" VM and starts it on two screens.
# It uses the newest zcenery-live-amd64.iso from this folder (make iso puts both in vm/) or from Downloads.
set -eu
VM=Zcenery
DIR=$(cd "$(dirname "$0")" && pwd)
STORE="$HOME/VirtualBox VMs/$VM"
VBOX=$(command -v VBoxManage || echo /Applications/VirtualBox.app/Contents/MacOS/VBoxManage)
fail() { echo "$1"; echo "Press Enter to close."; read -r _; exit 1; }

[ -x "$VBOX" ] || fail "VirtualBox is not installed. Get it from virtualbox.org, then run this again."

# Find the newest .iso: next to this file or in Downloads.
ISO=$(ls -t "$DIR"/zcenery-live-amd64*.iso "$HOME"/Downloads/zcenery-live-amd64*.iso 2>/dev/null | head -1 || true)
[ -n "$ISO" ] || fail "No zcenery-live-amd64.iso found. Build one in the repo with: make iso"
echo "Using $ISO"

if "$VBOX" showvminfo "$VM" --machinereadable 2>/dev/null | grep -q '^VMState="running"'; then
  "$VBOX" controlvm "$VM" poweroff >/dev/null; sleep 3
fi
# A VM that was removed from VirtualBox but kept on disk is added back, not created again.
if ! "$VBOX" showvminfo "$VM" >/dev/null 2>&1 && [ -f "$STORE/$VM.vbox" ]; then
  "$VBOX" registervm "$STORE/$VM.vbox"
fi
if ! "$VBOX" showvminfo "$VM" >/dev/null 2>&1; then
  echo "Creating the $VM virtual machine ..."
  "$VBOX" createvm --name "$VM" --ostype Debian_64 --register >/dev/null
  "$VBOX" storagectl "$VM" --name IDE --add ide
fi
# Same settings every time, so a changed setting can't break it.
"$VBOX" modifyvm "$VM" --memory 4096 --cpus 2 --graphicscontroller vmsvga --vram 128 \
  --monitorcount 2 --accelerate3d off --mouse usbtablet --boot1 dvd --boot2 none --boot3 none --boot4 none
"$VBOX" storageattach "$VM" --storagectl IDE --port 1 --device 0 --type dvddrive --medium "$ISO"

"$VBOX" startvm "$VM" --type gui
# Turn on screen 2 (the same as View > Virtual Screen 2 > Enable).
sleep 5
"$VBOX" controlvm "$VM" setvideomodehint 1280 800 32 1 yes || echo "Turn on screen 2 with View > Virtual Screen 2 > Enable."
echo "Zcenery is starting. You can close this window."
