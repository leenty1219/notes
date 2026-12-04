---
title: "AVAssetVariant.VideoAttributes.LayoutAttributes"
path: /documentation/avfoundation/avassetvariant/videoattributes-swift.class/layoutattributes
url: https://developer.apple.com/documentation/avfoundation/avassetvariant/videoattributes-swift.class/layoutattributes
kind: class
module: AVFoundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# AVAssetVariant.VideoAttributes.LayoutAttributes

*Class*

Attributes that describe the layout of video content.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
class LayoutAttributes
```

## Topics

### Accessing attributes

- [`stereoViewComponents`](layoutattributes/stereoviewcomponents.md) — Attributes that describe the video’s stereo components.
- [`projectionType`](layoutattributes/projectiontype.md) — Describes the video projection.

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

### Inspecting the attributes

- [`codecTypes`](codectypes.md) — The video sample codec types present in the variant’s renditions.
- [`nominalFrameRate`](nominalframerate.md) — The nominal frame rate of the variant’s renditions.
- [`presentationSize`](presentationsize.md) — The presentation size of the variant’s renditions.
- [`videoRange`](videorange.md) — The video range of the variant.
- [`AVVideoRange`](../../avvideorange.md) — Constants that describe a video variant’s dynamic range.
- [`videoLayoutAttributes`](videolayoutattributes.md) — Attributes that describe the layout of the video content.
