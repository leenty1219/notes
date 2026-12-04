---
title: "AVPlayerInterstitialEvent.Restrictions"
path: /documentation/avfoundation/avplayerinterstitialevent/restrictions-swift.struct
url: https://developer.apple.com/documentation/avfoundation/avplayerinterstitialevent/restrictions-swift.struct
kind: struct
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# AVPlayerInterstitialEvent.Restrictions

*Structure*

Constants that define restrictions on the playback of interstitial content.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
struct Restrictions
```

## Topics

### Configure

- [`constrainsSeekingForwardInPrimaryContent`](restrictions-swift.struct/constrainsseekingforwardinprimarycontent.md) — A restriction that indicates the event doesn’t allow seeking forward within an interstitial item.
- [`requiresPlaybackAtPreferredRateForAdvancement`](restrictions-swift.struct/requiresplaybackatpreferredrateforadvancement.md) — A restriction that indicates the event doesn’t allow advancing the current time within an interstitial item.

### Initializing a restriction

- [`init(rawValue:)`](restrictions-swift.struct/init(rawvalue_)~856649.md) — Creates a restriction with an integer.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Managing restrictions

- [`restrictions`](restrictions-swift.property.md) — The restrictions the event imposes on the playback of interstitial content.
