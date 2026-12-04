---
title: "AVPlayer.TimeControlStatus"
path: /documentation/avfoundation/avplayer/timecontrolstatus-swift.enum
url: https://developer.apple.com/documentation/avfoundation/avplayer/timecontrolstatus-swift.enum
kind: enum
module: AVFoundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# AVPlayer.TimeControlStatus

*Enumeration*

Constants that indicate the state of playback control.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
enum TimeControlStatus
```

## Topics

### Status values

- [`AVPlayer.TimeControlStatus.paused`](timecontrolstatus-swift.enum/paused.md) — A state that indicates the player paused playback indefinitely.
- [`AVPlayer.TimeControlStatus.waitingToPlayAtSpecifiedRate`](timecontrolstatus-swift.enum/waitingtoplayatspecifiedrate.md) — A state that indicates that the player is waiting for network conditions to improve before it can start or resume playback.
- [`AVPlayer.TimeControlStatus.playing`](timecontrolstatus-swift.enum/playing.md) — A state that indicates that the player is currently playing media.

### Initializers

- [`init(rawValue:)`](timecontrolstatus-swift.enum/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Configuring waiting behavior

- [`automaticallyWaitsToMinimizeStalling`](automaticallywaitstominimizestalling.md) — A Boolean value that indicates whether the player should automatically delay playback in order to minimize stalling.
- [`reasonForWaitingToPlay`](reasonforwaitingtoplay.md) — The reason the player is currently waiting for playback to begin or resume.
- [`AVPlayer.WaitingReason`](waitingreason.md) — The reasons a player is waiting to begin or resume playback.
- [`timeControlStatus`](timecontrolstatus-swift.property.md) — A value that indicates whether playback is in progress, paused indefinitely, or waiting for network conditions to improve.
- [`playImmediately(atRate:)`](playimmediately(atrate_)~34a8f5.md) — Plays the available media data immediately, at the specified rate.
