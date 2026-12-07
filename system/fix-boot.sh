#!/usr/bin/env bash
# Apply the boot fixes diagnosed on the original Arch Linux workstation.
set -euo pipefail
(( EUID == 0 )) || { echo 'Run with sudo bash system/fix-boot.sh' >&2; exit 1; }

packages=(wireless-regdb rtkit upower)
if grep -q 'vendor_id.*AuthenticAMD' /proc/cpuinfo; then
    packages+=(amd-ucode)
fi
pacman -S --needed --noconfirm "${packages[@]}"

# The existing microcode hook embeds AMD microcode into the early initramfs.
if grep -q 'vendor_id.*AuthenticAMD' /proc/cpuinfo; then
    grep -Eq '^HOOKS=.*\bmicrocode\b' /etc/mkinitcpio.conf || {
        echo 'The microcode hook is missing: configure mkinitcpio before rebuilding.' >&2
        exit 1
    }
    mkinitcpio -P
fi

if [[ -d /etc/bluetooth ]]; then
    chmod 755 /etc/bluetooth
fi
systemctl enable --now upower.service
systemctl start rtkit-daemon.service
echo 'Boot fixes applied. Reboot to load the CPU microcode and regulatory database.'
