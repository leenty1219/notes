---
title: "toMinimizeStalls"
path: /documentation/avfoundation/avplayer/waitingreason/tominimizestalls
url: https://developer.apple.com/documentation/avfoundation/avplayer/waitingreason/tominimizestalls
kind: property
module: AVFoundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# toMinimizeStalls

*Type Property*

The player is waiting for appropriate playback conditions before starting playback.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
static let toMinimizeStalls: AVPlayer.WaitingReason
```

## Discussion

Playback continues at the specified rate when conditions allow playback to begin without stalling. Playback also continues if the player item’s playback buffer is full and no further buffering of media data is possible.

## See Also

### Player waiting reasons

- [`evaluatingBufferingRate`](evaluatingbufferingrate.md) — The player is waiting because it’s monitoring the buffer’s fill rate to determine whether playback is likely to complete without interruptions.
- [`noItemToPlay`](noitemtoplay.md) — The player is waiting because there’s no item to play.
- [`interstitialEvent`](interstitialevent.md) — The player is waiting for an interstitial event to complete.
- [`waitingForCoordinatedPlayback`](waitingforcoordinatedplayback.md) — The player is waiting for another participant in a coordinated playback session.
