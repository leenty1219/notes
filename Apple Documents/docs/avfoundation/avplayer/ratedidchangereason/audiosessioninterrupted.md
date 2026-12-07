---
title: "audioSessionInterrupted"
path: /documentation/avfoundation/avplayer/ratedidchangereason/audiosessioninterrupted
url: https://developer.apple.com/documentation/avfoundation/avplayer/ratedidchangereason/audiosessioninterrupted
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# audioSessionInterrupted

*Type Property*

The system interrupts the app’s audio session.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```swift
static let audioSessionInterrupted: AVPlayer.RateDidChangeReason
```

## See Also

### Rate change reasons

- [`appBackgrounded`](appbackgrounded.md) — An app transitions to the background.
- [`setRateCalled`](setratecalled.md) — An app makes a call to set the player’s rate.
- [`setRateFailed`](setratefailed.md) — An attempt to change the player’s rate fails.
