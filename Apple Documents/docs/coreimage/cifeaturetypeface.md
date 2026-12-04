---
title: "CIFeatureTypeFace"
path: /documentation/coreimage/cifeaturetypeface
url: https://developer.apple.com/documentation/coreimage/cifeaturetypeface
kind: var
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# CIFeatureTypeFace

*Global Variable*

A Core Image feature type for person’s face.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
let CIFeatureTypeFace: String
```

## Discussion

To detect faces in an image or video, pass this to `/CIDetector/detectorOfType:context:options:`

Use the [`CIFaceFeature`](cifacefeature.md) class to find more information about the detected face.

## See Also

### Feature Types

- [`CIFeatureTypeRectangle`](cifeaturetyperectangle.md) — A Core Image feature type for rectangular object.
- [`CIFeatureTypeQRCode`](cifeaturetypeqrcode.md) — A Core Image feature type for QR code object.
- [`CIFeatureTypeText`](cifeaturetypetext.md) — A Core Image feature type for text.
