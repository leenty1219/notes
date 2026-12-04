---
title: "CIDetectorTypeFace"
path: /documentation/coreimage/cidetectortypeface
url: https://developer.apple.com/documentation/coreimage/cidetectortypeface
kind: var
module: Core Image
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+"
---

# CIDetectorTypeFace

*Global Variable*

A detector that searches for faces in a still image or video, returning [`CIFaceFeature`](cifacefeature.md) objects that provide information about detected faces.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+

```swift
let CIDetectorTypeFace: String
```

## Discussion

For better accuracy and performance in face detection, use the [`CIDetectorImageOrientation`](cidetectorimageorientation.md) key to specify the image orientation when using the [`features(in:options:)`](cidetector/features(in_options_)~d6d6ee.md) method.

## See Also

### Constants

- [`CIDetectorTypeRectangle`](cidetectortyperectangle.md) — A detector that searches for rectangular areas in a still image or video, returning [`CIRectangleFeature`](cirectanglefeature.md) objects that provide information about detected regions.
- [`CIDetectorTypeQRCode`](cidetectortypeqrcode.md) — A detector that searches for Quick Response codes (a type of 2D barcode) in a still image or video, returning [`CIQRCodeFeature`](ciqrcodefeature.md) objects that provide information about detected barcodes.
- [`CIDetectorTypeText`](cidetectortypetext.md) — A detector that searches for text in a still image or video, returning [`CITextFeature`](citextfeature.md) objects that provide information about detected regions.
