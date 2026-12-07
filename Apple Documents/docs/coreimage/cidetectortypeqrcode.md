---
title: "CIDetectorTypeQRCode"
path: /documentation/coreimage/cidetectortypeqrcode
url: https://developer.apple.com/documentation/coreimage/cidetectortypeqrcode
kind: var
module: Core Image
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+"
---

# CIDetectorTypeQRCode

*Global Variable*

A detector that searches for Quick Response codes (a type of 2D barcode) in a still image or video, returning [`CIQRCodeFeature`](ciqrcodefeature.md) objects that provide information about detected barcodes.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+

```swift
let CIDetectorTypeQRCode: String
```

## See Also

### Constants

- [`CIDetectorTypeFace`](cidetectortypeface.md) — A detector that searches for faces in a still image or video, returning [`CIFaceFeature`](cifacefeature.md) objects that provide information about detected faces.
- [`CIDetectorTypeRectangle`](cidetectortyperectangle.md) — A detector that searches for rectangular areas in a still image or video, returning [`CIRectangleFeature`](cirectanglefeature.md) objects that provide information about detected regions.
- [`CIDetectorTypeText`](cidetectortypetext.md) — A detector that searches for text in a still image or video, returning [`CITextFeature`](citextfeature.md) objects that provide information about detected regions.
