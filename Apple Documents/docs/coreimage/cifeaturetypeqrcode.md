---
title: "CIFeatureTypeQRCode"
path: /documentation/coreimage/cifeaturetypeqrcode
url: https://developer.apple.com/documentation/coreimage/cifeaturetypeqrcode
kind: var
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# CIFeatureTypeQRCode

*Global Variable*

A Core Image feature type for QR code object.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
let CIFeatureTypeQRCode: String
```

## Discussion

To detect QR codes in an image or video, pass this to `/CIDetector/detectorOfType:context:options:`

Use the [`CIQRCodeFeature`](ciqrcodefeature.md) class to find more information about the detected QR code.

## See Also

### Feature Types

- [`CIFeatureTypeFace`](cifeaturetypeface.md) — A Core Image feature type for person’s face.
- [`CIFeatureTypeRectangle`](cifeaturetyperectangle.md) — A Core Image feature type for rectangular object.
- [`CIFeatureTypeText`](cifeaturetypetext.md) — A Core Image feature type for text.
