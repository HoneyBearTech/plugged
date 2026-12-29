# Update 0.9.10

This update has security fixes, so submit it instead of 0.9.9 if that one isn't in the Store yet (then also paste [What's new in 0.9.9](07-update-0.9.9.md#whats-new-in-this-version) under this version's list).

## Packages

Remove the older `.msix` files and upload both (version `0.9.10.0`):

- `Plugged_0.9.10_x64.msix` (Release run's `plugged-msstore` artifact)
- `Plugged_0.9.10_arm64.msix` (`plugged-msstore-arm64` artifact)

## What's new in this version

```
• Now in Vietnamese (Tiếng Việt), the 14th language
• New in the plugged command: "plugged tui", an interactive screen in the terminal, and "plugged watch", which prints a line when a device is connected, disconnected or drops out
• Fixed: Intel I210 and some Broadcom network adapters were said to do 5 or 10 Gbps, and got a note about a slow link at their full 1 Gbps
• Fixed: Plugged could close while you edited the find box, after a full-width or no-break space
• "Search online" for a Bluetooth device leaves out more forms of its owner's name
• Fixed: when Safe eject failed, the drive's next dropout wasn't reported
• Security updates to the libraries Plugged uses
```

## Notes for certification

Paste [06-certification-notes.md](06-certification-notes.md). If 0.9.9 was never submitted, start with the line in [07-update-0.9.9.md](07-update-0.9.9.md#notes-for-certification) about the native Arm64 package.
