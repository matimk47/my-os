# Laptop, XR and phone reference

Owner's research, December 2026. **Unverified; recheck prices, SKUs and driver status before acting.** Prices are Polish retail.

## MacBook Air M5 reference (66.5 Wh)
| Workload | M5 | Our target |
|---|---|---|
| Idle, screen on, dim | ~1.6 W | < 2.0 W |
| Local 1080p video | ~3.8 W (17-18 h) | < 3.5 W |
| Light browsing/reading | ~4.6 W (14.5-15.5 h) | < 4.0 W |

## Candidates
| Tier | Model | Specs | Price (zł) | Notes |
|---|---|---|---|---|
| Beat M5 | Lenovo Yoga Slim 7i Aura 15.3" | Core Ultra 7 258V, 32 GB, 1 TB, 2x TB4, 70 Wh, 2.8K 120 Hz glossy IPS | ~5,899 | Best value Lunar Lake. Lock 60 Hz on battery. Update BIOS: CPU stuck at 400 MHz after 4+ h suspend. |
| Best perf/W | ThinkPad T14s Gen 6 Intel | 258V, 32 GB, 1 TB, 2x TB4, 58 Wh, 14" 1200p 60 Hz matte IPS | ~11,999-12,290 | Over 21 h in a review; top Linux support |
| Max Wh | ThinkPad X9-15 Gen 1 Aura | 258V, 32 GB, 1 TB, USB-C both sides, 80 Wh, 15.3" OLED | ~12,519 | Gains most from black UI or XR with screen off |
| ~3k new | HP OmniBook 5 16-BC1017NW | Ryzen 7 8840U, 16 GB LPDDR5-6400, 512 GB, 780M | ~3,000 | Testbed, will not beat M5. Verify DP Alt Mode on the SKU. |
| ~3k refurb | ThinkPad T14 Gen 4 AMD | Ryzen 5 PRO 7540U, 16 GB, 256-512 GB, 14" IPS | ~3,199-3,499 | Cleaner ACPI, dual USB-C DP, easy battery swap |
| ~3k new | IdeaPad Slim 3 16ARP10 | Ryzen 5 7535HS, 16 GB DDR5-4800, 512 GB, 16" matte IPS, USB-C DP | ~2,599-2,961 | SO-DIMM idles slightly worse than LPDDR5 |
| Ex-lease | ThinkPad T480 | i5-8350U, 8 GB, 256 GB, 14" FHD, TB3 | ~900-1,000 | Hot-swap battery up to 72 Wh (~117-246 zł); weakest efficiency |
| Ex-lease | ThinkPad T14 Gen 2 AMD | Ryzen 5 PRO 5650U, 8-40 GB, 128-512 GB, 14" FHD | ~959-2,469 | Screwed-in battery. Watch for listings without SSD/OS. |
| Ex-lease | HP EliteBook 845 G8 | Ryzen 5 PRO 5650U, 16 GB, 240-512 GB, 14" FHD IPS | ~1,220-1,907 | Screwed-in battery; good value |

Ex-lease machines: allow ~150-250 zł for a new battery; shops usually guarantee only ~1 h of runtime.

## Wait triggers
- **Lunar Lake:** 256V/258V with 60 Hz matte IPS or 70+ Wh, and dual USB-C DP Alt Mode, at ~3,000-3,500 zł as Panther Lake displaces stock.
- **ARM64:** official Snapdragon X2 Linux support (Debian late 2026, Ubuntu certification H1 2027) with verified sleep, audio and DP Alt Mode.
- **Watch:** AMD Zen 5c (Krackan Point, Ryzen AI 300).
- **Avoid:** Snapdragon X1 Elite (incomplete Linux support); Asahi M1/M2 (sleep drain, no hibernate, tied to its kernel).
- **NVIDIA:** `nvidia-open` (Turing/RTX 20+) now, Nova + NVK long term. Skip NVDRIVER for desktops unless it gains display output (compute-only in late-2026 tests).

## Parked phone track
The project began as a phone OS (OnePlus 6/6T, then Pixel 8 / Fairphone 5). It moved to laptop and tower for bigger batteries (57-80 Wh), no modem wake-locks, no bootloader brick risk, and hardware available today.
- sdm845 dropped: USB 2.0 only, no DP Alt Mode. Fairphone 6 dropped USB 3 / DP Alt Mode.
- Revisit when Snapdragon 8 Gen 3 (SM8650, e.g. OnePlus 12) or SM8750 has all three on mainline: suspend under ~0.5%/h; full audio DSP/SoundWire with PipeWire/BT; Community/stable Testing tier with DP Alt Mode, Iris video decode (H.264/HEVC/VP9) and UFS/Wi-Fi.
- Old estimate at 3,300 mAh: multi-day to 1+ week Wi-Fi idle, ~15-25+ h OLED reading, ~8-12+ h local video.
