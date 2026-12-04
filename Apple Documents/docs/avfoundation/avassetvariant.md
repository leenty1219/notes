---
title: "AVAssetVariant"
path: /documentation/avfoundation/avassetvariant
url: https://developer.apple.com/documentation/avfoundation/avassetvariant
kind: class
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# AVAssetVariant

*Class*

An object that represents a bit rate variant.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
class AVAssetVariant
```

## Topics

### Configuring attributes

- [`audioAttributes`](avassetvariant/audioattributes-swift.property.md) — The audio rendition attributes for the variant.
- [`AVAssetVariant.AudioAttributes`](avassetvariant/audioattributes-swift.class.md) — An object that defines the audio attributes for an asset variant.
- [`videoAttributes`](avassetvariant/videoattributes-swift.property.md) — The video rendition attributes for the variant.
- [`AVAssetVariant.VideoAttributes`](avassetvariant/videoattributes-swift.class.md) — An object that defines the video attributes for an asset variant.

### Configuring bit rate

- [`averageBitRate`](avassetvariant/averagebitrate-5p1oh.md) — The average bit rate for the variant.
- [`peakBitRate`](avassetvariant/peakbitrate-9hzpi.md) — The peak bit rate for the variant.

### Accessing the URL

- [`url`](avassetvariant/url.md) — Provides URL to media playlist corresponding to variant

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Creating a variant qualifier

- [`init(variant:)`](avassetvariantqualifier/init(variant_)~8eff19.md) — Creates a variant qualifier with an asset variant.
- [`init(predicate:)`](avassetvariantqualifier/init(predicate_)~d18389.md) — Creates a variant qualifier with a predicate.
