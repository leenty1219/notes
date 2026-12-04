---
title: "AVMetricPlayerItemLikelyToKeepUpEvent"
path: /documentation/avfoundation/avmetricplayeritemlikelytokeepupevent
url: https://developer.apple.com/documentation/avfoundation/avmetricplayeritemlikelytokeepupevent
kind: class
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# AVMetricPlayerItemLikelyToKeepUpEvent

*Class*

An event that represents when playback is likely to continue without stalling.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
class AVMetricPlayerItemLikelyToKeepUpEvent
```

## Topics

### Inspecting the event

- [`loadedTimeRanges`](avmetricplayeritemlikelytokeepupevent/loadedtimeranges-8yzws.md)
- [`timeTaken`](avmetricplayeritemlikelytokeepupevent/timetaken.md)
- [`variant`](avmetricplayeritemlikelytokeepupevent/variant.md)

## Relationships

### Inherits From

- [`AVMetricEvent`](avmetricevent.md) — A base class that represents a metric event.

### Inherited By

- [`AVMetricPlayerItemInitialLikelyToKeepUpEvent`](avmetricplayeriteminitiallikelytokeepupevent.md) — An event that represents the initial state for whether playback is likely to continue without stalling.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Buffering

- [`AVMetricPlayerItemStallEvent`](avmetricplayeritemstallevent.md) — An event that represents when playback stalls.
- [`AVMetricPlayerItemInitialLikelyToKeepUpEvent`](avmetricplayeriteminitiallikelytokeepupevent.md) — An event that represents the initial state for whether playback is likely to continue without stalling.
