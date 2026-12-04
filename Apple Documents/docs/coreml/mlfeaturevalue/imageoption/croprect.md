---
title: "cropRect"
path: /documentation/coreml/mlfeaturevalue/imageoption/croprect
url: https://developer.apple.com/documentation/coreml/mlfeaturevalue/imageoption/croprect
kind: property
module: Core ML
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# cropRect

*Type Property*

The option you use to crop an image when creating an image feature value.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
static let cropRect: MLFeatureValue.ImageOption
```

## Discussion

Use this value as a dictionary key for the `options` argument of an image-based `MLFeatureValue` initializer. Pair this key with a [`VNImageCropAndScaleOption`](../../../vision/vnimagecropandscaleoption.md) value in the initializer’s `options` dictionary. For example, see [`init(CGImage:pixelsWide:pixelsHigh:pixelFormatType:options:)`](../init(cgimage_pixelswide_pixelshigh_pixelformattype_options_)-2zg43~1e1c4a.md).

## See Also

### Image options keys

- [`cropAndScale`](cropandscale.md) — The option you use to crop and scale an image when creating an image feature value.
