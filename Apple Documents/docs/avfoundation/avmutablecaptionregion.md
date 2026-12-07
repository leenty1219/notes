---
title: "AVMutableCaptionRegion"
path: /documentation/avfoundation/avmutablecaptionregion
url: https://developer.apple.com/documentation/avfoundation/avmutablecaptionregion
kind: class
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# AVMutableCaptionRegion

*Class*

A mutable caption region subclass that you use to create new caption regions.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
class AVMutableCaptionRegion
```

## Topics

### Creating a caption region

- [`init()`](avmutablecaptionregion/init().md) — Creates a caption region.
- [`init(identifier:)`](avmutablecaptionregion/init(identifier_)~f2299b.md) — Creates a caption region that has an identifier.

### Configuring the region

- [`origin`](avmutablecaptionregion/origin.md) — The region’s top-left position.
- [`size`](avmutablecaptionregion/size.md) — The height and width of the region.
- [`displayAlignment`](avmutablecaptionregion/displayalignment.md) — The alignment of lines for the region.
- [`scroll`](avmutablecaptionregion/scroll.md) — The scroll mode of the region.
- [`writingMode`](avmutablecaptionregion/writingmode.md) — The block and inline progression direction of the region.

## Relationships

### Inherits From

- [`AVCaptionRegion`](avcaptionregion.md) — An object that represents the region in which the system presents a caption.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSMutableCopying`](../foundation/nsmutablecopying.md) — A protocol that mutable objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### Regions

- [`AVCaptionRegion`](avcaptionregion.md) — An object that represents the region in which the system presents a caption.
