---
title: "AVCaptionRegion.WritingMode"
path: /documentation/avfoundation/avcaptionregion/writingmode-swift.enum
url: https://developer.apple.com/documentation/avfoundation/avcaptionregion/writingmode-swift.enum
kind: enum
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# AVCaptionRegion.WritingMode

*Enumeration*

Constants that indicate the writing mode for a region.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
enum WritingMode
```

## Topics

### Writing modes

- [`AVCaptionRegion.WritingMode.leftToRightAndTopToBottom`](writingmode-swift.enum/lefttorightandtoptobottom.md) — A left-to-right and top-to-bottom writing mode.
- [`AVCaptionRegion.WritingMode.topToBottomAndRightToLeft`](writingmode-swift.enum/toptobottomandrighttoleft.md) — A top-to-bottom and right-to-left writing mode.

### Initializers

- [`init(rawValue:)`](writingmode-swift.enum/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing the writing mode

- [`writingMode`](writingmode-swift.property.md) — The block and inline progression direction of the region.
