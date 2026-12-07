---
title: "MLImageSizeConstraint"
path: /documentation/coreml/mlimagesizeconstraint
url: https://developer.apple.com/documentation/coreml/mlimagesizeconstraint
kind: class
module: Core ML
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+"
---

# MLImageSizeConstraint

*Class*

A list or range of sizes that augment an image constraint’s default size.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+

```swift
class MLImageSizeConstraint
```

## Overview

You use an `MLImageSizeConstraint` to express what image sizes of an image feature a model will accept as input or produce as output.

Use [`type`](mlimagesizeconstraint/type.md) to determine which properties describe what image sizes the model’s image feature expects as input or produces as output.

If `type` is:

- [`MLImageSizeConstraintType.range`](mlimagesizeconstrainttype/range.md), the image feature accepts any image that has a width in [`pixelsWideRange`](mlimagesizeconstraint/pixelswiderange.md) and a height in [`pixelsHighRange`](mlimagesizeconstraint/pixelshighrange.md).
- [`MLImageSizeConstraintType.enumerated`](mlimagesizeconstrainttype/enumerated.md), the image feature accepts any image size listed in [`enumeratedImageSizes`](mlimagesizeconstraint/enumeratedimagesizes.md).
- [`MLImageSizeConstraintType.unspecified`](mlimagesizeconstrainttype/unspecified.md), the `MLImageSizeConstraint` instance is not configured and should be ignored. Instead, use the image feature’s default image size constraint, defined by [`pixelsWide`](mlimageconstraint/pixelswide.md) and [`pixelsHigh`](mlimageconstraint/pixelshigh.md).

![Graph diagram showing the constraint’s rectangle defined by the width and height ranges of the constraint, and a blue rectangle, representing a valid image size. The diagram’s X-axis spans from 0 to 250 pixels and the Y-axis spans from 0 to 200 pixels. The constraint rectangle, which has a dashed outline, has a width that spans from 50 to 250 pixels, and a height that spans from 100 to 200 pixels. The sample image size has its lower-left corner at the graph’s origin and its upper-right corner is within the bounds of the constraint rectangle, at 150 pixels wide by 180 pixels high.](https://developer.apple.com/images/com.apple.coreml/media-3027121@2x.png)

## Topics

### Determining relevant constraints

- [`type`](mlimagesizeconstraint/type.md) — Indicator of which properties to inspect for this image size constraint.
- [`MLImageSizeConstraintType`](mlimagesizeconstrainttype.md) — The modes that determine how the model defines a feature’s image size constraint.

### Accessing the image size ranges

- [`pixelsWideRange`](mlimagesizeconstraint/pixelswiderange.md) — The range of widths a model’s image feature accepts as input or produces as output.
- [`pixelsHighRange`](mlimagesizeconstraint/pixelshighrange.md) — The range of heights a model’s image feature accepts as input or produces as output.

### Accessing the enumerated image sizes

- [`enumeratedImageSizes`](mlimagesizeconstraint/enumeratedimagesizes.md) — An array of image sizes a model’s image feature accepts as input or produces as output.
- [`MLImageSize`](mlimagesize.md) — The width and height of an image feature size.

### Initializers

- [`init(coder:)`](mlimagesizeconstraint/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### Inspecting acceptable sizes

- [`sizeConstraint`](mlimageconstraint/sizeconstraint.md) — Additional sizes this image feature supports.
