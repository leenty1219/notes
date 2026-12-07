---
title: "CIFeature"
path: /documentation/coreimage/cifeature
url: https://developer.apple.com/documentation/coreimage/cifeature
kind: class
module: Core Image
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+"
---

# CIFeature

*Class*

The abstract superclass for objects representing notable features detected in an image.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+

```swift
class CIFeature
```

## Overview

> **Note**
>
> In macOS 10.13, iOS 11, and tvOS 11 or later, the Vision framework replaces these classes for identifying and analyzing image features. See [`VNObservation`](../vision/vnobservation.md))

A `CIFeature` object represents a portion of an image that a detector believes matches its criteria. Subclasses of CIFeature holds additional information specific to the detector that discovered the feature.

## Topics

### Feature Properties

- [`bounds`](cifeature/bounds.md) — The rectangle that holds discovered feature.
- [`type`](cifeature/type.md) — The type of feature that was discovered.

### Feature Types

- [`CIFeatureTypeFace`](cifeaturetypeface.md) — A Core Image feature type for person’s face.
- [`CIFeatureTypeRectangle`](cifeaturetyperectangle.md) — A Core Image feature type for rectangular object.
- [`CIFeatureTypeQRCode`](cifeaturetypeqrcode.md) — A Core Image feature type for QR code object.
- [`CIFeatureTypeText`](cifeaturetypetext.md) — A Core Image feature type for text.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`CIFaceFeature`](cifacefeature.md) — Information about a face detected in a still or video image.
- [`CIQRCodeFeature`](ciqrcodefeature.md) — Information about a Quick Response code detected in a still or video image.
- [`CIRectangleFeature`](cirectanglefeature.md) — Information about a rectangular region detected in a still or video image.
- [`CITextFeature`](citextfeature.md) — Information about a text that was detected in a still or video image.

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
- [`CIFaceFeature`](cifacefeature.md) — Information about a face detected in a still or video image.
- [`CIRectangleFeature`](cirectanglefeature.md) — Information about a rectangular region detected in a still or video image.
- [`CITextFeature`](citextfeature.md) — Information about a text that was detected in a still or video image.
- [`CIQRCodeFeature`](ciqrcodefeature.md) — Information about a Quick Response code detected in a still or video image.
