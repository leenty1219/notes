---
title: "AVAssetVariant.AudioAttributes"
path: /documentation/avfoundation/avassetvariant/audioattributes-swift.class
url: https://developer.apple.com/documentation/avfoundation/avassetvariant/audioattributes-swift.class
kind: class
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# AVAssetVariant.AudioAttributes

*Class*

An object that defines the audio attributes for an asset variant.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
class AudioAttributes
```

## Topics

### Inspecting audio attributes

- [`formatIDs`](audioattributes-swift.class/formatids.md) — The audio formats of the renditions present in the variant.
- [`renditionSpecificAttributes(for:)`](audioattributes-swift.class/renditionspecificattributes(for_)~d8b28a.md) — Returns specific attributes for the media option.
- [`AVAssetVariant.AudioAttributes.RenditionSpecificAttributes`](audioattributes-swift.class/renditionspecificattributes.md) — An object that represents attributes specific to a particular rendition.

## Relationships

### Inherits From

- [`NSObject`](../../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Configuring attributes

- [`audioAttributes`](audioattributes-swift.property.md) — The audio rendition attributes for the variant.
- [`videoAttributes`](videoattributes-swift.property.md) — The video rendition attributes for the variant.
- [`AVAssetVariant.VideoAttributes`](videoattributes-swift.class.md) — An object that defines the video attributes for an asset variant.
