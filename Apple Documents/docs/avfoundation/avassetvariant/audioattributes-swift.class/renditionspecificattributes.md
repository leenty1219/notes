---
title: "AVAssetVariant.AudioAttributes.RenditionSpecificAttributes"
path: /documentation/avfoundation/avassetvariant/audioattributes-swift.class/renditionspecificattributes
url: https://developer.apple.com/documentation/avfoundation/avassetvariant/audioattributes-swift.class/renditionspecificattributes
kind: class
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# AVAssetVariant.AudioAttributes.RenditionSpecificAttributes

*Class*

An object that represents attributes specific to a particular rendition.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
class RenditionSpecificAttributes
```

## Topics

### Accessing attributes

- [`channelCount`](renditionspecificattributes/channelcount.md) — The count of audio channels in the rendition.
- [`isBinaural`](renditionspecificattributes/isbinaural.md) — A Boolean value that indicates the variant is best suited for delivery to headphones.
- [`isImmersive`](renditionspecificattributes/isimmersive.md) — A Boolean value that indicates whether this variant contains virtualized or otherwise preprocessed audio content suitable for various purposes.
- [`isDownmix`](renditionspecificattributes/isdownmix.md) — A Boolean value that indicates whether the variant is a downmix derivative of other media of greater channel count.

## Relationships

### Inherits From

- [`NSObject`](../../../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../../../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../../../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../../../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../../../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Inspecting audio attributes

- [`formatIDs`](formatids.md) — The audio formats of the renditions present in the variant.
- [`renditionSpecificAttributes(for:)`](renditionspecificattributes(for_)~d8b28a.md) — Returns specific attributes for the media option.
