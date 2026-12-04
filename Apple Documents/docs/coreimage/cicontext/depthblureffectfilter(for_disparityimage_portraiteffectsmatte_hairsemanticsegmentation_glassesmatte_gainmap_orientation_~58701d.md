---
title: "depthBlurEffectFilter(for:disparityImage:portraitEffectsMatte:hairSemanticSegmentation:glassesMatte:gainMap:orientation:options:)"
path: /documentation/coreimage/cicontext/depthblureffectfilter(for:disparityimage:portraiteffectsmatte:hairsemanticsegmentation:glassesmatte:gainmap:orientation:options:)
url: https://developer.apple.com/documentation/coreimage/cicontext/depthblureffectfilter(for:disparityimage:portraiteffectsmatte:hairsemanticsegmentation:glassesmatte:gainmap:orientation:options:)
kind: method
module: Core Image
platforms: "iOS 14.1+, iPadOS 14.1+, Mac Catalyst 14.1+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+"
---

# depthBlurEffectFilter(for:disparityImage:portraitEffectsMatte:hairSemanticSegmentation:glassesMatte:gainMap:orientation:options:)

*Instance Method*

Create a [`CIFilter`](../cifilter-swift.class.md) instance for the supplied image data that can be used to apply a depth blur effect created with the supplied auxiliary images.

**Availability:** iOS 14.1+, iPadOS 14.1+, Mac Catalyst 14.1+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+

```swift
func depthBlurEffectFilter(for image: CIImage, disparityImage: CIImage, portraitEffectsMatte: CIImage?, hairSemanticSegmentation: CIImage?, glassesMatte: CIImage?, gainMap: CIImage?, orientation: CGImagePropertyOrientation, options: [AnyHashable : Any]? = nil) -> CIFilter?
```

## Parameters

- `image`: The image object to apply the depth blur effect to.
- `disparityImage`: The auxiliary disparity image. For more information, see [`auxiliaryDisparity`](../ciimageoption/auxiliarydisparity.md).
- `portraitEffectsMatte`: The auxiliary portrait effects matte image. For more information, see [`auxiliaryPortraitEffectsMatte`](../ciimageoption/auxiliaryportraiteffectsmatte.md).
- `hairSemanticSegmentation`: The auxiliary semantic segmentation hair matte image. For more information, see [`auxiliarySemanticSegmentationHairMatte`](../ciimageoption/auxiliarysemanticsegmentationhairmatte.md).
- `glassesMatte`: The auxiliary glasses matte image. For more information, see [`auxiliarySemanticSegmentationGlassesMatte`](../ciimageoption/auxiliarysemanticsegmentationglassesmatte.md).
- `gainMap`: The auxiliary gain map image. For more information, see [`auxiliaryHDRGainMap`](../ciimageoption/auxiliaryhdrgainmap.md).
- `orientation`: The intended display orientation for the image.
- `options`: Reserved for future use.

## Discussion

The receiver context is used to render the image in order to get the facial landmarks used to create the effect. The auxiliary images used to create the filter can be obtained from a JPEG or HEIC file containing embedded portrait effects matte data.

## See Also

### Related Documentation

- [`CIImageOption`](../ciimageoption.md)
- [Configuring camera capture to collect a Portrait Effects matte](../../avfoundation/configuring-camera-capture-to-collect-a-portrait-effects-matte.md) — Prepare your app to capture a portrait effects matte when taking photos.

### Creating Depth Blur Filters

- [`depthBlurEffectFilter(for:disparityImage:portraitEffectsMatte:hairSemanticSegmentation:orientation:options:)`](depthblureffectfilter(for_disparityimage_portraiteffectsmatte_hairsemanticsegmentation_orientation_options_)~5ad847.md) — Create a [`CIFilter`](../cifilter-swift.class.md) instance for the supplied image data that can be used to apply a depth blur effect created with the supplied auxiliary images.
- [`depthBlurEffectFilter(for:disparityImage:portraitEffectsMatte:orientation:options:)`](depthblureffectfilter(for_disparityimage_portraiteffectsmatte_orientation_options_)~27a314.md) — Create a [`CIFilter`](../cifilter-swift.class.md) instance for the supplied image data that can be used to apply a depth blur effect created with the supplied auxiliary images.
- [`depthBlurEffectFilter(forImageData:options:)`](depthblureffectfilter(forimagedata_options_)~0a3d57.md) — Create a [`CIFilter`](../cifilter-swift.class.md) instance for the supplied image data that can be used to apply a depth blur effect.
- [`depthBlurEffectFilter(forImageURL:options:)`](depthblureffectfilter(forimageurl_options_)~318ff5.md) — Create a [`CIFilter`](../cifilter-swift.class.md) instance for the supplied image URL that can be used to apply a depth blur effect.
