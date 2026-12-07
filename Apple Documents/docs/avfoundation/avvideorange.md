---
title: "AVVideoRange"
path: /documentation/avfoundation/avvideorange
url: https://developer.apple.com/documentation/avfoundation/avvideorange
kind: struct
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVVideoRange

*Structure*

Constants that describe a video variant’s dynamic range.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct AVVideoRange
```

## Topics

### Video ranges

- [`pq`](avvideorange/pq.md) — Indicates Perceptual Quantizer (PQ) high-dynamic-range video.
- [`hlg`](avvideorange/hlg.md) — Indicates Hybrid-Log Gamma (HLG) high-dynamic-range video.
- [`sdr`](avvideorange/sdr.md) — Indicates standard-dynamic-range (SDR) video.

### Initializers

- [`init(rawValue:)`](avvideorange/init(rawvalue_)~856649.md) — Creates a video range with a string.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Inspecting the attributes

- [`codecTypes`](avassetvariant/videoattributes-swift.class/codectypes.md) — The video sample codec types present in the variant’s renditions.
- [`nominalFrameRate`](avassetvariant/videoattributes-swift.class/nominalframerate.md) — The nominal frame rate of the variant’s renditions.
- [`presentationSize`](avassetvariant/videoattributes-swift.class/presentationsize.md) — The presentation size of the variant’s renditions.
- [`videoRange`](avassetvariant/videoattributes-swift.class/videorange.md) — The video range of the variant.
- [`videoLayoutAttributes`](avassetvariant/videoattributes-swift.class/videolayoutattributes.md) — Attributes that describe the layout of the video content.
- [`AVAssetVariant.VideoAttributes.LayoutAttributes`](avassetvariant/videoattributes-swift.class/layoutattributes.md) — Attributes that describe the layout of video content.
