# Update 0.9.9

The Store has 0.9.0 (x64 only). This update brings 0.9.1 to 0.9.9 and the first native package for Windows on Arm.

## Packages

Remove `Plugged_0.9.0_x64.msix` and upload both (version `0.9.9.0`). If a 0.9.4 to 0.9.8 package is already there, replace it too:

- `Plugged_0.9.9_x64.msix` (Release run's `plugged-msstore` artifact)
- `Plugged_0.9.9_arm64.msix` (`plugged-msstore-arm64` artifact)

## What's new in this version

```
• Now in 13 languages: English, العربية, বাংলা, Deutsch, Español, Français, हिन्दी, Italiano, 日本語, Português (Brasil), اردو, 简体中文 and 繁體中文. Plugged follows your PC's language, or choose one in Settings › Appearance
• Fixed: JSON reports, including those in a Fleet folder, contained device IDs that can hold serial numbers. They're now left out unless you tick Include serial numbers in the Export menu
• Runs natively on Windows on Arm PCs, without emulation
• Right-click an issue to copy it: the message alone for a search engine, or with the advice and hardware ID for an AI chat. Names you gave your devices and serial numbers are left out
• Fixed: on some motherboards, DDR3 and DDR4 memory running at its full speed was shown as running at half of it
• Fixed: 2.5 Gbps network adapters could be said to do 5 Gbps
• Fixed: some gaming mice were listed as keyboards
• Fixed: graphics cards wired for 8 PCIe lanes, such as the RTX 5060 Ti and RTX 4060, were shown as slow at their full speed
• Fewer false slow-link warnings: laptop graphics cards and drives on the link their maker gave them, newer drives in PCIe 3.0 slots, and network cards with enough lanes now get a short note instead
• Fixed: Radeon RX 5000 and newer cards always looked like they ran at full speed. Windows doesn't report their link to the slot, and Plugged now says so
```

## Notes for certification

Paste [06-certification-notes.md](06-certification-notes.md) with this as its first line:

```
New in this submission: a native Arm64 package next to the x64 one. Same app, same source, same single capability (runFullTrust).
```
