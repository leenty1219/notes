---
title: "playingInterstitial"
path: /documentation/avfoundation/avcoordinatedplaybacksuspension/reason-swift.struct/playinginterstitial
url: https://developer.apple.com/documentation/avfoundation/avcoordinatedplaybacksuspension/reason-swift.struct/playinginterstitial
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# playingInterstitial

*Type Property*

A participant is playing content other than the primary content.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```swift
static let playingInterstitial: AVCoordinatedPlaybackSuspension.Reason
```

## Discussion

Interstitials are content a player presents that’s unrelated to the primary content, such as advertisements and legal warnings.

## See Also

### Suspension reasons

- [`audioSessionInterrupted`](audiosessioninterrupted.md) — The system interrupts a participant’s audio session.
- [`coordinatedPlaybackNotPossible`](coordinatedplaybacknotpossible.md) — It’s not possible for a participant to start or resume coordinated playback.
- [`stallRecovery`](stallrecovery.md) — The player object is buffering media data after a stall.
- [`userActionRequired`](useractionrequired.md) — A playback object requires user intervention to resume playback.
- [`userIsChangingCurrentTime`](userischangingcurrenttime.md) — A participant is actively changing the current time.
