---
title: "cropAndScale"
path: /documentation/coreml/mlfeaturevalue/imageoption/cropandscale
url: https://developer.apple.com/documentation/coreml/mlfeaturevalue/imageoption/cropandscale
kind: property
module: Core ML
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# cropAndScale

*Type Property*

The option you use to crop and scale an image when creating an image feature value.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
static let cropAndScale: MLFeatureValue.ImageOption
```

## Discussion

Use this value as a dictionary key for the `options` argument of an image-based `MLFeatureValue` initializer. Pair this key with a [`VNImageCropAndScaleOption`](../../../vision/vnimagecropandscaleoption.md) value in the initializer’s `options` dictionary. For example, see [`init(cgImage:pixelsWide:pixelsHigh:pixelFormatType:options:)`](../init(cgimage_pixelswide_pixelshigh_pixelformattype_options_)-1pdp4~b4bdab.md).

## See Also

### Image options keys

- [`cropRect`](croprect.md) — The option you use to crop an image when creating an image feature value.
