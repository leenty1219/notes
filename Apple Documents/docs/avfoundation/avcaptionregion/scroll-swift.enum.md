---
title: "AVCaptionRegion.Scroll"
path: /documentation/avfoundation/avcaptionregion/scroll-swift.enum
url: https://developer.apple.com/documentation/avfoundation/avcaptionregion/scroll-swift.enum
kind: enum
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# AVCaptionRegion.Scroll

*Enumeration*

Constants that indicate the scrolling effects the system applies to a region.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
enum Scroll
```

## Topics

### Scroll values

- [`AVCaptionRegion.Scroll.none`](scroll-swift.enum/none.md) — A type that indicates no scrolling.
- [`AVCaptionRegion.Scroll.rollUp`](scroll-swift.enum/rollup.md) — A type that indicates a roll-up scroll effect.

### Initializers

- [`init(rawValue:)`](scroll-swift.enum/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing the scroll mode

- [`scroll`](scroll-swift.property.md) — The scroll mode of the region.
