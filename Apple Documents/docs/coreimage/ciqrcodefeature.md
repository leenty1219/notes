---
title: "CIQRCodeFeature"
path: /documentation/coreimage/ciqrcodefeature
url: https://developer.apple.com/documentation/coreimage/ciqrcodefeature
kind: class
module: Core Image
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+"
---

# CIQRCodeFeature

*Class*

Information about a Quick Response code detected in a still or video image.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+

```swift
class CIQRCodeFeature
```

## Overview

> **Note**
>
> In macOS 10.13, iOS 11, and tvOS 11 or later, the Vision framework replaces these classes for identifying and analyzing image features. See [`VNDetectBarcodesRequest`](../vision/vndetectbarcodesrequest.md))

A QR code is a two-dimensional barcode using the ISO/IEC 18004:2006 standard. The properties of a CIQRCodeFeature object identify the corners of the barcode in the image perspective and provide the decoded message.

To detect QR codes in an image or video, choose [`CIDetectorTypeQRCode`](cidetectortypeqrcode.md) type when initializing a [`CIDetector`](cidetector.md) object.

## Topics

### Locating a Detected Feature

- [`bounds`](ciqrcodefeature/bounds-swift.property.md) — A rectangle that indicates the position and extent of the QR code feature in image coordinates.

### Decoding a Detected Barcode

- [`messageString`](ciqrcodefeature/messagestring.md) — The string decoded from the detected barcode.
- [`symbolDescriptor`](ciqrcodefeature/symboldescriptor-swift.property.md) — An abstract representation of a QR Code symbol.

### Identifying the Corners of a Detected Barcode

- [`bottomLeft`](ciqrcodefeature/bottomleft-swift.property.md) — The image coordinate of the lower-left corner of the detected QR code.
- [`bottomRight`](ciqrcodefeature/bottomright-swift.property.md) — The image coordinate of the lower-right corner of the detected QR code.
- [`topLeft`](ciqrcodefeature/topleft-swift.property.md) — The image coordinate of the upper-left corner of the detected QR code.
- [`topRight`](ciqrcodefeature/topright-swift.property.md) — The image coordinate of the upper-right corner of the detected QR code.

### Initializers

- [`init(coder:)`](ciqrcodefeature/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`CIFeature`](cifeature.md) — The abstract superclass for objects representing notable features detected in an image.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### Image Feature Detection

- [`CIDetector`](cidetector.md) — An image processor that identifies notable features, such as faces and barcodes, in a still image or video.
- [`CIFeature`](cifeature.md) — The abstract superclass for objects representing notable features detected in an image.
- [`CIFaceFeature`](cifacefeature.md) — Information about a face detected in a still or video image.
- [`CIRectangleFeature`](cirectanglefeature.md) — Information about a rectangular region detected in a still or video image.
- [`CITextFeature`](citextfeature.md) — Information about a text that was detected in a still or video image.
