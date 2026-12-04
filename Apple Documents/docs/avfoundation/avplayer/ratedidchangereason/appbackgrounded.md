---
title: "appBackgrounded"
path: /documentation/avfoundation/avplayer/ratedidchangereason/appbackgrounded
url: https://developer.apple.com/documentation/avfoundation/avplayer/ratedidchangereason/appbackgrounded
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# appBackgrounded

*Type Property*

An app transitions to the background.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```swift
static let appBackgrounded: AVPlayer.RateDidChangeReason
```

## See Also

### Rate change reasons

- [`audioSessionInterrupted`](audiosessioninterrupted.md) — The system interrupts the app’s audio session.
- [`setRateCalled`](setratecalled.md) — An app makes a call to set the player’s rate.
- [`setRateFailed`](setratefailed.md) — An attempt to change the player’s rate fails.
