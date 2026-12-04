---
title: "CIRectangleFeature"
path: /documentation/coreimage/cirectanglefeature
url: https://developer.apple.com/documentation/coreimage/cirectanglefeature
kind: class
module: Core Image
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+"
---

# CIRectangleFeature

*Class*

Information about a rectangular region detected in a still or video image.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+

```swift
class CIRectangleFeature
```

## Overview

> **Note**
>
> In macOS 10.13, iOS 11, and tvOS 11 or later, the Vision framework replaces these classes for identifying and analyzing image features. See [`VNDetectFaceRectanglesRequest`](../vision/vndetectfacerectanglesrequest.md))

A detected rectangle feature is not necessarily rectangular in the plane of the image; rather, the feature identifies a shape that may be rectangular in space (for example a book on a desk) but which appears as a four-sided polygon in the image. The properties of a `CIRectangleFeature` object identify its four corners in image coordinates.

You can use rectangle feature detection together with the `CIPerspectiveCorrection` filter to transform the feature to a normal orientation.

To detect rectangles in an image or video, choose [`CIDetectorTypeRectangle`](cidetectortyperectangle.md) when initializing a [`CIDetector`](cidetector.md) object, and use the `CIDetectorAspectRatio` and `CIDetectorFocalLength` options to specify the approximate shape of rectangular features to search for. The detector returns at most one rectangle feature, the most prominent found in the image.

## Topics

### Locating a Detected Feature

- [`bounds`](cirectanglefeature/bounds-swift.property.md) — A rectangle indicating the position and extent of the feature in image coordinates.

### Identifying the Corners of a Detected Rectangle

- [`bottomLeft`](cirectanglefeature/bottomleft-swift.property.md) — The lower-left corner of the detected rectangle, in image coordinates.
- [`bottomRight`](cirectanglefeature/bottomright-swift.property.md) — The lower-right corner of the detected rectangle, in image coordinates.
- [`topLeft`](cirectanglefeature/topleft-swift.property.md) — The upper-left corner of the detected rectangle, in image coordinates.
- [`topRight`](cirectanglefeature/topright-swift.property.md) — The upper-right corner of the detected rectangle, in image coordinates.

## Relationships

### Inherits From

- [`CIFeature`](cifeature.md) — The abstract superclass for objects representing notable features detected in an image.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Image Feature Detection

- [`CIDetector`](cidetector.md) — An image processor that identifies notable features, such as faces and barcodes, in a still image or video.
- [`CIFeature`](cifeature.md) — The abstract superclass for objects representing notable features detected in an image.
- [`CIFaceFeature`](cifacefeature.md) — Information about a face detected in a still or video image.
- [`CITextFeature`](citextfeature.md) — Information about a text that was detected in a still or video image.
- [`CIQRCodeFeature`](ciqrcodefeature.md) — Information about a Quick Response code detected in a still or video image.
