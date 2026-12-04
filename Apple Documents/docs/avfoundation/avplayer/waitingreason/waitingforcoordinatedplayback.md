---
title: "waitingForCoordinatedPlayback"
path: /documentation/avfoundation/avplayer/waitingreason/waitingforcoordinatedplayback
url: https://developer.apple.com/documentation/avfoundation/avplayer/waitingreason/waitingforcoordinatedplayback
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# waitingForCoordinatedPlayback

*Type Property*

The player is waiting for another participant in a coordinated playback session.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```swift
static let waitingForCoordinatedPlayback: AVPlayer.WaitingReason
```

## See Also

### Player waiting reasons

- [`evaluatingBufferingRate`](evaluatingbufferingrate.md) — The player is waiting because it’s monitoring the buffer’s fill rate to determine whether playback is likely to complete without interruptions.
- [`noItemToPlay`](noitemtoplay.md) — The player is waiting because there’s no item to play.
- [`toMinimizeStalls`](tominimizestalls.md) — The player is waiting for appropriate playback conditions before starting playback.
- [`interstitialEvent`](interstitialevent.md) — The player is waiting for an interstitial event to complete.
