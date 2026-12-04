---
title: "AVPlayerInterstitialEvent.TimelineOccupancy"
path: /documentation/avfoundation/avplayerinterstitialevent/timelineoccupancy-swift.enum
url: https://developer.apple.com/documentation/avfoundation/avplayerinterstitialevent/timelineoccupancy-swift.enum
kind: enum
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# AVPlayerInterstitialEvent.TimelineOccupancy

*Enumeration*

Constants that specify how an event occupies time on an integrated timeline.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
enum TimelineOccupancy
```

## Topics

### Values

- [`AVPlayerInterstitialEvent.TimelineOccupancy.singlePoint`](timelineoccupancy-swift.enum/singlepoint.md) — The event occupies a single point on the integrated timeline.
- [`AVPlayerInterstitialEvent.TimelineOccupancy.fill`](timelineoccupancy-swift.enum/fill.md) — The event fills the integrated timeline with the duration of this event.

### Initializers

- [`init(rawValue:)`](timelineoccupancy-swift.enum/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Inspecting timeline occupancy

- [`timelineOccupancy`](timelineoccupancy-swift.property.md) — An event’s occupancy on the integrated timeline.
- [`supplementsPrimaryContent`](supplementsprimarycontent.md) — A Boolean value that indicates whether an event supplements the primary content and should present with the primary item.
- [`contentMayVary`](contentmayvary.md) — A Boolean value that indicates whether an event’s content is dynamic and the server may respond with different interstitial assets for other participants in a coordinated playback session.
- [`plannedDuration`](plannedduration.md) — The planned duration of the event.
