---
title: "AVMetricMediaRendition"
path: /documentation/avfoundation/avmetricmediarendition
url: https://developer.apple.com/documentation/avfoundation/avmetricmediarendition
kind: class
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# AVMetricMediaRendition

*Class*

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
class AVMetricMediaRendition
```

## Topics

### Inspecting the rendition

- [`stableID`](avmetricmediarendition/stableid.md)
- [`url`](avmetricmediarendition/url.md)

### Initializers

- [`init(coder:)`](avmetricmediarendition/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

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
- [`AVMetricPlayerItemVariantSwitchEvent`](avmetricplayeritemvariantswitchevent.md) — An event that represents when the player completes a variant switch.
