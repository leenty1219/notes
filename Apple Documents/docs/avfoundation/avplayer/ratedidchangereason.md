---
title: "AVPlayer.RateDidChangeReason"
path: /documentation/avfoundation/avplayer/ratedidchangereason
url: https://developer.apple.com/documentation/avfoundation/avplayer/ratedidchangereason
kind: struct
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVPlayer.RateDidChangeReason

*Structure*

A structure that represents a rate change reason.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct RateDidChangeReason
```

## Topics

### Initializers

- [`init(rawValue:)`](ratedidchangereason/init(rawvalue_)~856649.md) — Creates a reason with a string value.

### Rate change reasons

- [`appBackgrounded`](ratedidchangereason/appbackgrounded.md) — An app transitions to the background.
- [`audioSessionInterrupted`](ratedidchangereason/audiosessioninterrupted.md) — The system interrupts the app’s audio session.
- [`setRateCalled`](ratedidchangereason/setratecalled.md) — An app makes a call to set the player’s rate.
- [`setRateFailed`](ratedidchangereason/setratefailed.md) — An attempt to change the player’s rate fails.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### User information keys

- [`rateDidChangeOriginatingParticipantKey`](ratedidchangeoriginatingparticipantkey.md) — A key to retrieve the identifier of the participant that originates the rate change.
- [`rateDidChangeReasonKey`](ratedidchangereasonkey.md) — A key to retrieve the reason for the rate change.
