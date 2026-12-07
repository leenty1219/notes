---
title: "AVMetricPlayerItemVariantSwitchEvent"
path: /documentation/avfoundation/avmetricplayeritemvariantswitchevent
url: https://developer.apple.com/documentation/avfoundation/avmetricplayeritemvariantswitchevent
kind: class
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# AVMetricPlayerItemVariantSwitchEvent

*Class*

An event that represents when the player completes a variant switch.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
class AVMetricPlayerItemVariantSwitchEvent
```

## Topics

### Inspecting the event

- [`didSucceed`](avmetricplayeritemvariantswitchevent/didsucceed.md)
- [`fromVariant`](avmetricplayeritemvariantswitchevent/fromvariant.md)
- [`loadedTimeRanges`](avmetricplayeritemvariantswitchevent/loadedtimeranges-5lkmg.md)
- [`toVariant`](avmetricplayeritemvariantswitchevent/tovariant.md)
- [`audioRendition`](avmetricplayeritemvariantswitchevent/audiorendition.md) — Represents the currently selected video rendition’s identifiers.
- [`videoRendition`](avmetricplayeritemvariantswitchevent/videorendition.md) — Represents the currently selected video rendition’s identifiers.
- [`subtitleRendition`](avmetricplayeritemvariantswitchevent/subtitlerendition.md) — Represents the currently selected audio rendition’s identifiers.

## Relationships

### Inherits From

- [`AVMetricEvent`](avmetricevent.md) — A base class that represents a metric event.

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

### HTTP Live Streaming

- [`AVMetricMediaResourceRequestEvent`](avmetricmediaresourcerequestevent.md) — An event that represents a media resource request.
- [`AVMetricContentKeyRequestEvent`](avmetriccontentkeyrequestevent.md) — An event that represents a live streaming content key resource request.
- [`AVMetricHLSMediaSegmentRequestEvent`](avmetrichlsmediasegmentrequestevent.md) — An event that represents a live streaming media segment resource request.
- [`AVMetricHLSPlaylistRequestEvent`](avmetrichlsplaylistrequestevent.md) — An event that represents a live streaming playlist resource request.
- [`AVMetricPlayerItemVariantSwitchStartEvent`](avmetricplayeritemvariantswitchstartevent.md) — An event that represents when the player attempts a variant switch.
- [`AVMetricMediaRendition`](avmetricmediarendition.md)
