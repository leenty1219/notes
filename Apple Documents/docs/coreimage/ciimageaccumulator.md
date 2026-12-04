---
title: "CIImageAccumulator"
path: /documentation/coreimage/ciimageaccumulator
url: https://developer.apple.com/documentation/coreimage/ciimageaccumulator
kind: class
module: Core Image
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+"
---

# CIImageAccumulator

*Class*

An object that manages feedback-based image processing for tasks such as painting or fluid simulation.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+

```swift
class CIImageAccumulator
```

## Overview

The `CIImageAccumulator` class enables feedback-based image processing for such things as iterative painting operations or fluid dynamics simulations. You use `CIImageAccumulator` objects in conjunction with other Core Image classes, such as  [`CIFilter`](cifilter-swift.class.md), [`CIImage`](ciimage.md), [`CIVector`](civector.md), and [`CIContext`](cicontext.md), to take advantage of the built-in Core Image filters when processing images.

## Topics

### Initializing an Image Accumulator

- [`init(extent:format:)`](ciimageaccumulator/init(extent_format_)~64bc94.md) — Initializes an image accumulator with the specified extent and pixel format.
- [`init(extent:format:colorSpace:)`](ciimageaccumulator/init(extent_format_colorspace_)~936ce5.md) — Initializes an image accumulator with the specified extent, pixel format, and color space.

### Setting an Image

- [`setImage(_:)`](ciimageaccumulator/setimage(__)~2918c0.md) — Sets the contents of the image accumulator to the contents of the specified image object.
- [`setImage(_:dirtyRect:)`](ciimageaccumulator/setimage(__dirtyrect_)~d4bfb8.md) — Updates an image accumulator with a subregion of an image object.

### Obtaining Data From an Image Accumulator

- [`extent`](ciimageaccumulator/extent.md) — The extent of the image associated with the image accumulator.
- [`format`](ciimageaccumulator/format.md) — The pixel format of the image accumulator.
- [`image()`](ciimageaccumulator/image().md) — Returns the current contents of the image accumulator.

### Resetting an Accumulator

- [`clear()`](ciimageaccumulator/clear().md) — Resets the accumulator, discarding any pending updates and the current content.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
