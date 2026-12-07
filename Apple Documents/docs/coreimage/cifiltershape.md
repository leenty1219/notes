---
title: "CIFilterShape"
path: /documentation/coreimage/cifiltershape
url: https://developer.apple.com/documentation/coreimage/cifiltershape
kind: class
module: Core Image
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+"
---

# CIFilterShape

*Class*

A description of the bounding shape of a filter and the domain of definition for a filter operation.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+

```swift
class CIFilterShape
```

## Overview

You use `CIFilterShape` objects in conjunction with Core Image classes, such as [`CIFilter`](cifilter-swift.class.md), [`CIKernel`](cikernel.md), and [`CISampler`](cisampler.md), to create custom filters.

## Topics

### Initializing a Filter Shape

- [`init(rect:)`](cifiltershape/init(rect_)~faab18.md) — Initializes a filter shape object with a rectangle.

### Inspecting a Filter Shape

- [`extent`](cifiltershape/extent.md) — The extent of the filter shape.

### Modifying a Filter Shape

- [`insetBy(x:y:)`](cifiltershape/insetby(x_y_)~b4c9db.md) — Modifies a filter shape object so that it is inset by the specified x and y values.
- [`intersect(with:)`](cifiltershape/intersect(with_)-8iw~21b694.md) — Creates a filter shape object that represents the intersection of the current filter shape and the specified filter shape object.
- [`intersect(with:)`](cifiltershape/intersect(with_)-2o2n8~92e59e.md) — Creates a filter shape that represents the intersection of the current filter shape and a rectangle.
- [`transform(by:interior:)`](cifiltershape/transform(by_interior_)~0c6a3b.md) — Creates a filter shape that results from applying a transform to the current filter shape.
- [`union(with:)`](cifiltershape/union(with_)-52mnd~ff4b7b.md) — Creates a filter shape that results from the union of the current filter shape and another filter shape object.
- [`union(with:)`](cifiltershape/union(with_)-75ebo~12ce89.md) — Creates a filter shape that results from the union of the current filter shape and a rectangle.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Custom Filters

- [Writing Custom Kernels](writing-custom-kernels.md) — Write your own custom kernels in either the Core Image Kernel Language or the Metal Shading Language.
- [`CIKernel`](cikernel.md) — A GPU-based image-processing routine used to create custom Core Image filters.
- [`CIColorKernel`](cicolorkernel.md) — A GPU-based image-processing routine that processes only the color information in images, used to create custom Core Image filters.
- [`CIWarpKernel`](ciwarpkernel.md) — A GPU-based image-processing routine that processes only the geometry information in an image, used to create custom Core Image filters.
- [`CIBlendKernel`](ciblendkernel.md) — A GPU-based image-processing routine that is optimized for blending two images.
- [`CISampler`](cisampler.md) — An object that retrieves pixel samples for processing by a filter kernel.
- [`CIFormat`](ciformat.md) — Pixel data formats for image input, output, and processing.
