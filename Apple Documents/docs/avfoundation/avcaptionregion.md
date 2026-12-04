---
title: "AVCaptionRegion"
path: /documentation/avfoundation/avcaptionregion
url: https://developer.apple.com/documentation/avfoundation/avcaptionregion
kind: class
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# AVCaptionRegion

*Class*

An object that represents the region in which the system presents a caption.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
class AVCaptionRegion
```

## Overview

The framework defines four regions, and doesn’t support configuring region settings.

## Topics

### Accessing defined regions

- [`appleITTTop`](avcaptionregion/appleitttop.md) — The top region for iTT format captions.
- [`appleITTBottom`](avcaptionregion/appleittbottom.md) — The bottom region for iTT format captions.
- [`appleITTLeft`](avcaptionregion/appleittleft.md) — The left region for iTT format captions.
- [`appleITTRight`](avcaptionregion/appleittright.md) — The right region for iTT format captions.
- [`subRipTextBottom`](avcaptionregion/subriptextbottom.md) — The bottom caption region for SubRip Text (SRT) format captions.

### Identifying a region

- [`identifier`](avcaptionregion/identifier.md) — A string that identifies the region.

### Accessing dimensions

- [`AVCaptionDimension`](avcaptiondimension.md) — A structure that defines a caption dimension.

### Accessing the location

- [`origin`](avcaptionregion/origin.md) — The region’s top-left position.
- [`AVCaptionPoint`](avcaptionpoint.md) — A structure that defines the origin point for a caption.

### Accessing the size

- [`size`](avcaptionregion/size.md) — The height and width of the region.
- [`AVCaptionSize`](avcaptionsize.md) — A structure that defines the height and width of a caption.

### Accessing the display alignment

- [`displayAlignment`](avcaptionregion/displayalignment-swift.property.md) — The alignment of lines for the region.
- [`AVCaptionRegion.DisplayAlignment`](avcaptionregion/displayalignment-swift.enum.md) — Constants that indicate the alignment of lines in a region.

### Accessing the scroll mode

- [`scroll`](avcaptionregion/scroll-swift.property.md) — The scroll mode of the region.
- [`AVCaptionRegion.Scroll`](avcaptionregion/scroll-swift.enum.md) — Constants that indicate the scrolling effects the system applies to a region.

### Accessing the writing mode

- [`writingMode`](avcaptionregion/writingmode-swift.property.md) — The block and inline progression direction of the region.
- [`AVCaptionRegion.WritingMode`](avcaptionregion/writingmode-swift.enum.md) — Constants that indicate the writing mode for a region.

### Processing regions

- [`mutableCopy(with:)`](avcaptionregion/mutablecopy(with_)~c79e23.md) — Creates a mutable copy of a caption region.
- [`encode(with:)`](avcaptionregion/encode(with_)~108736.md) — Encodes the region using the specified encoder.
- [`isEqual(_:)`](avcaptionregion/isequal(__)~bb77a6.md) — Returns a Boolean value that indicates whether an object equals another.

### Initializers

- [`init(coder:)`](avcaptionregion/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`AVMutableCaptionRegion`](avmutablecaptionregion.md) — A mutable caption region subclass that you use to create new caption regions.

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

- [`AVMutableCaptionRegion`](avmutablecaptionregion.md) — A mutable caption region subclass that you use to create new caption regions.
