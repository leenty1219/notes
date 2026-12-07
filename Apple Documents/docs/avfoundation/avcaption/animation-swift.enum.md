---
title: "AVCaption.Animation"
path: /documentation/avfoundation/avcaption/animation-swift.enum
url: https://developer.apple.com/documentation/avfoundation/avcaption/animation-swift.enum
kind: enum
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# AVCaption.Animation

*Enumeration*

Animation options for a caption.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
enum Animation
```

## Topics

### Animations

- [`AVCaption.Animation.none`](animation-swift.enum/none.md) — No animation.
- [`AVCaption.Animation.characterReveal`](animation-swift.enum/characterreveal.md) — A character reveal animation.

### Initializers

- [`init(rawValue:)`](animation-swift.enum/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing animation

- [`animation`](animation-swift.property.md) — The animation that the system applies to this caption.
