# Tower inventory

Read-only inspection of the dev machine, 2026-12-27. Refresh before any disk or boot work.

| Part | Value |
|---|---|
| CPU | AMD Ryzen 7 7800X3D, 8C/16T |
| RAM | 32 GB (30 GiB usable) |
| dGPU | NVIDIA RTX 4070 SUPER 12 GB (AD104, Ada); drives the only connected monitor, 2560x1440 over DP |
| iGPU | AMD Raphael (Radeon 610M), amdgpu loaded, nothing connected |
| Board | MSI B650 GAMING PLUS WIFI, UEFI |
| Network | Realtek RTL8125 2.5GbE (r8169); MediaTek MT7922 Wi-Fi (mt7921e) |
| Audio | Realtek ALC1220 (snd_hda_intel) |

## Current system
Artix, dinit, elogind, Hyprland 0.57.2, linux-tkg 7.4.0, `nvidia-open-dkms` 620.85.02, Mesa 26.3.2, PipeWire 1.6.12. The running kernel has USER_NS, PSI, the cgroup freezer and nouveau as a module. Rust 1.100.1, bubblewrap, and QEMU with KVM are installed.

Notable apps: Steam, Proton tools, VS Code, Godot, Vesktop, Ghostty, Kitty, mpv, Docker, Flatpak.

## Boot
Boots via the "Artix Limine" EFI entry; an older "Artix" entry and "UEFI OS" also exist, and GRUB is installed. ESP: 512 MB FAT, ~300 MB free. ESP contents and Limine config were not read (needs root).

## Disks
| Disk | Use | State |
|---|---|---|
| Samsung 990 PRO 2 TB | ESP; Artix root 593 GB ext4; games 1.2 TB ext4 | root 97% full (19 GB available); games 88% |
| Crucial P3 2 TB | LVM: 1.5 TB and 297.5 GB ext4 volumes | `diskct`: 59% full, 612 GB free (re-measured later that day); other: 90% |

## Space for my-os
The owner chose **`diskct`** (1.5 TB ext4 in LVM on the Crucial P3) on 2026-12-27. That approves the location, not the operation: confirm with the owner right before resizing.

- It holds live data: game libraries, a rescue copy of an old system, project backups and a loop-mounted build cache. Check backups and unmount first.
- my-os gets a new logical volume, so the partition table does not change. Check first whether the volume group already has free extents (needs root); if so, no shrink is needed.
- Otherwise: `e2fsck`, shrink ext4 below the target, shrink the volume, then grow ext4 to fit. The wrong order destroys data.
- Until then, use a VM disk image file on this volume. That needs no resize. The VM cannot use the NVIDIA card while Artix drives the display with it.
