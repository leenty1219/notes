---
title: "AVCoordinatedPlaybackSuspension.Reason"
path: /documentation/avfoundation/avcoordinatedplaybacksuspension/reason-swift.struct
url: https://developer.apple.com/documentation/avfoundation/avcoordinatedplaybacksuspension/reason-swift.struct
kind: struct
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# AVCoordinatedPlaybackSuspension.Reason

*Structure*

Constants that identify playback suspension reasons.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```swift
struct Reason
```

## Topics

### Suspension reasons

- [`audioSessionInterrupted`](reason-swift.struct/audiosessioninterrupted.md) — The system interrupts a participant’s audio session.
- [`coordinatedPlaybackNotPossible`](reason-swift.struct/coordinatedplaybacknotpossible.md) — It’s not possible for a participant to start or resume coordinated playback.
- [`playingInterstitial`](reason-swift.struct/playinginterstitial.md) — A participant is playing content other than the primary content.
- [`stallRecovery`](reason-swift.struct/stallrecovery.md) — The player object is buffering media data after a stall.
- [`userActionRequired`](reason-swift.struct/useractionrequired.md) — A playback object requires user intervention to resume playback.
- [`userIsChangingCurrentTime`](reason-swift.struct/userischangingcurrenttime.md) — A participant is actively changing the current time.

### Initializers

- [`init(_:)`](reason-swift.struct/init(__)~00a2b9.md) — Creates a suspension with a string.
- [`init(rawValue:)`](reason-swift.struct/init(rawvalue_)~856649.md) — Creates a suspension with a raw string value.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Inspecting a suspension

- [`beginDate`](begindate.md) — The time the suspension begins.
- [`reason`](reason-swift.property.md) — The reason for the suspension.
