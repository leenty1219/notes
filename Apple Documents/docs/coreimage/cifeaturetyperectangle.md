---
title: "CIFeatureTypeRectangle"
path: /documentation/coreimage/cifeaturetyperectangle
url: https://developer.apple.com/documentation/coreimage/cifeaturetyperectangle
kind: var
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# CIFeatureTypeRectangle

*Global Variable*

A Core Image feature type for rectangular object.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
let CIFeatureTypeRectangle: String
```

## Discussion

To detect rectangles in an image or video, pass this to `/CIDetector/detectorOfType:context:options:`

Use the [`CIRectangleFeature`](cirectanglefeature.md) class to find more information about the detected rectangle.

## See Also

### Feature Types

- [`CIFeatureTypeFace`](cifeaturetypeface.md) — A Core Image feature type for person’s face.
- [`CIFeatureTypeQRCode`](cifeaturetypeqrcode.md) — A Core Image feature type for QR code object.
- [`CIFeatureTypeText`](cifeaturetypetext.md) — A Core Image feature type for text.
