---
title: "userActionRequired"
path: /documentation/avfoundation/avcoordinatedplaybacksuspension/reason-swift.struct/useractionrequired
url: https://developer.apple.com/documentation/avfoundation/avcoordinatedplaybacksuspension/reason-swift.struct/useractionrequired
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# userActionRequired

*Type Property*

A playback object requires user intervention to resume playback.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```swift
static let userActionRequired: AVCoordinatedPlaybackSuspension.Reason
```

## See Also

### Suspension reasons

- [`audioSessionInterrupted`](audiosessioninterrupted.md) — The system interrupts a participant’s audio session.
- [`coordinatedPlaybackNotPossible`](coordinatedplaybacknotpossible.md) — It’s not possible for a participant to start or resume coordinated playback.
- [`playingInterstitial`](playinginterstitial.md) — A participant is playing content other than the primary content.
- [`stallRecovery`](stallrecovery.md) — The player object is buffering media data after a stall.
- [`userIsChangingCurrentTime`](userischangingcurrenttime.md) — A participant is actively changing the current time.
