---
title: "CIFeatureTypeText"
path: /documentation/coreimage/cifeaturetypetext
url: https://developer.apple.com/documentation/coreimage/cifeaturetypetext
kind: var
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# CIFeatureTypeText

*Global Variable*

A Core Image feature type for text.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
let CIFeatureTypeText: String
```

## Discussion

To detect text in an image or video, pass this to `/CIDetector/detectorOfType:context:options:`

Use the [`CITextFeature`](citextfeature.md) class to find more information about the detected text.

## See Also

### Feature Types

- [`CIFeatureTypeFace`](cifeaturetypeface.md) — A Core Image feature type for person’s face.
- [`CIFeatureTypeRectangle`](cifeaturetyperectangle.md) — A Core Image feature type for rectangular object.
- [`CIFeatureTypeQRCode`](cifeaturetypeqrcode.md) — A Core Image feature type for QR code object.
