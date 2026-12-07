---
title: "AVPlayer.WaitingReason"
path: /documentation/avfoundation/avplayer/waitingreason
url: https://developer.apple.com/documentation/avfoundation/avplayer/waitingreason
kind: struct
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVPlayer.WaitingReason

*Structure*

The reasons a player is waiting to begin or resume playback.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct WaitingReason
```

## Topics

### Player waiting reasons

- [`evaluatingBufferingRate`](waitingreason/evaluatingbufferingrate.md) — The player is waiting because it’s monitoring the buffer’s fill rate to determine whether playback is likely to complete without interruptions.
- [`noItemToPlay`](waitingreason/noitemtoplay.md) — The player is waiting because there’s no item to play.
- [`toMinimizeStalls`](waitingreason/tominimizestalls.md) — The player is waiting for appropriate playback conditions before starting playback.
- [`interstitialEvent`](waitingreason/interstitialevent.md) — The player is waiting for an interstitial event to complete.
- [`waitingForCoordinatedPlayback`](waitingreason/waitingforcoordinatedplayback.md) — The player is waiting for another participant in a coordinated playback session.

### Initializers

- [`init(rawValue:)`](waitingreason/init(rawvalue_)~856649.md) — Creates a waiting reason with a string value.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Configuring waiting behavior

- [`automaticallyWaitsToMinimizeStalling`](automaticallywaitstominimizestalling.md) — A Boolean value that indicates whether the player should automatically delay playback in order to minimize stalling.
- [`reasonForWaitingToPlay`](reasonforwaitingtoplay.md) — The reason the player is currently waiting for playback to begin or resume.
- [`timeControlStatus`](timecontrolstatus-swift.property.md) — A value that indicates whether playback is in progress, paused indefinitely, or waiting for network conditions to improve.
- [`AVPlayer.TimeControlStatus`](timecontrolstatus-swift.enum.md) — Constants that indicate the state of playback control.
- [`playImmediately(atRate:)`](playimmediately(atrate_)~34a8f5.md) — Plays the available media data immediately, at the specified rate.
