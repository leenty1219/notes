---
title: "shadingImage"
path: /documentation/coreimage/cishadedmaterial/shadingimage
url: https://developer.apple.com/documentation/coreimage/cishadedmaterial/shadingimage
kind: property
module: Core Image
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+"
---

# shadingImage

*Instance Property*

The image to use as the height field.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+

```swift
var shadingImage: CIImage? { get set }
```

## Discussion

The resulting image has greater heights with lighter shades, and lesser heights (lower areas) with darker shades.

## See Also

### Instance Properties

- [`inputImage`](inputimage.md) — The image to use as an input image.
- [`scale`](scale.md) — The scale of the effect.
