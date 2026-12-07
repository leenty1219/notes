---
title: "CIDetector"
path: /documentation/coreimage/cidetector
url: https://developer.apple.com/documentation/coreimage/cidetector
kind: class
module: Core Image
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+"
---

# CIDetector

*Class*

An image processor that identifies notable features, such as faces and barcodes, in a still image or video.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+

```swift
class CIDetector
```

## Overview

> **Note**
>
>  In macOS 10.13, iOS 11, and tvOS 11 or later, the [`Vision`](../vision.md) framework replaces these classes for identifying and analyzing image features. See [`VNRequest`](../vision/vnrequest.md).

A `CIDetector` object uses image processing to search for and identify notable features (faces, rectangles, and barcodes) in a still image or video. Detected features are represented by [`CIFeature`](cifeature.md) objects that provide more information about each feature.

This class can maintain many state variables that can impact performance. So for best performance, reuse `CIDetector` instances instead of creating new ones.

## Topics

### Creating a Detector Object

- [`init(ofType:context:options:)`](cidetector/init(oftype_context_options_)~df3de8.md) — Creates and returns a configured detector.

### Using a Detector Object to Find Features

- [`features(in:)`](cidetector/features(in_)~43de3b.md) — Searches for features in an image.
- [`features(in:options:)`](cidetector/features(in_options_)~d6d6ee.md) — Searches for features in an image based on the specified image orientation.

### Constants

- [Detector Types](detector-types.md) — Strings used to declare the detector for which you are interested.
- [Detector Configuration Keys](detector-configuration-keys.md) — Keys used in the options dictionary to configure a detector.
- [Detector Accuracy Options](detector-accuracy-options.md) — Value options used to specify the desired accuracy of the detector.
- [Feature Detection Keys](feature-detection-keys.md) — Keys used in the options dictionary for [`features(in:options:)`](cidetector/features(in_options_)~d6d6ee.md).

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

## See Also

### Image Feature Detection

- [`CIFeature`](cifeature.md) — The abstract superclass for objects representing notable features detected in an image.
- [`CIFaceFeature`](cifacefeature.md) — Information about a face detected in a still or video image.
- [`CIRectangleFeature`](cirectanglefeature.md) — Information about a rectangular region detected in a still or video image.
- [`CITextFeature`](citextfeature.md) — Information about a text that was detected in a still or video image.
- [`CIQRCodeFeature`](ciqrcodefeature.md) — Information about a Quick Response code detected in a still or video image.
