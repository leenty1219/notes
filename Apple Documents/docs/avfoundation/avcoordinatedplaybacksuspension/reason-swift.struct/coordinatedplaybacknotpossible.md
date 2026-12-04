---
title: "coordinatedPlaybackNotPossible"
path: /documentation/avfoundation/avcoordinatedplaybacksuspension/reason-swift.struct/coordinatedplaybacknotpossible
url: https://developer.apple.com/documentation/avfoundation/avcoordinatedplaybacksuspension/reason-swift.struct/coordinatedplaybacknotpossible
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# coordinatedPlaybackNotPossible

*Type Property*

It’s not possible for a participant to start or resume coordinated playback.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```swift
static let coordinatedPlaybackNotPossible: AVCoordinatedPlaybackSuspension.Reason
```

## See Also

### Suspension reasons

- [`audioSessionInterrupted`](audiosessioninterrupted.md) — The system interrupts a participant’s audio session.
- [`playingInterstitial`](playinginterstitial.md) — A participant is playing content other than the primary content.
- [`stallRecovery`](stallrecovery.md) — The player object is buffering media data after a stall.
- [`userActionRequired`](useractionrequired.md) — A playback object requires user intervention to resume playback.
- [`userIsChangingCurrentTime`](userischangingcurrenttime.md) — A participant is actively changing the current time.
