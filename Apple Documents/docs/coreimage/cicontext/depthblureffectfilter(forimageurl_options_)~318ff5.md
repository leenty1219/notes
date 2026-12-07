---
title: "depthBlurEffectFilter(forImageURL:options:)"
path: /documentation/coreimage/cicontext/depthblureffectfilter(forimageurl:options:)
url: https://developer.apple.com/documentation/coreimage/cicontext/depthblureffectfilter(forimageurl:options:)
kind: method
module: Core Image
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+"
---

# depthBlurEffectFilter(forImageURL:options:)

*Instance Method*

Create a [`CIFilter`](../cifilter-swift.class.md) instance for the supplied image URL that can be used to apply a depth blur effect.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+

```swift
func depthBlurEffectFilter(forImageURL url: URL, options: [AnyHashable : Any]? = nil) -> CIFilter?
```

## Parameters

- `url`: The URL location of the image to apply the depth blur effect to.
- `options`: Reserved for future use.

## Discussion

The receiver context is used to render the image in order to get the facial landmarks used to create the effect.

## See Also

### Creating Depth Blur Filters

- [`depthBlurEffectFilter(for:disparityImage:portraitEffectsMatte:hairSemanticSegmentation:glassesMatte:gainMap:orientation:options:)`](depthblureffectfilter(for_disparityimage_portraiteffectsmatte_hairsemanticsegmentation_glassesmatte_gainmap_orientation_~58701d.md) — Create a [`CIFilter`](../cifilter-swift.class.md) instance for the supplied image data that can be used to apply a depth blur effect created with the supplied auxiliary images.
- [`depthBlurEffectFilter(for:disparityImage:portraitEffectsMatte:hairSemanticSegmentation:orientation:options:)`](depthblureffectfilter(for_disparityimage_portraiteffectsmatte_hairsemanticsegmentation_orientation_options_)~5ad847.md) — Create a [`CIFilter`](../cifilter-swift.class.md) instance for the supplied image data that can be used to apply a depth blur effect created with the supplied auxiliary images.
- [`depthBlurEffectFilter(for:disparityImage:portraitEffectsMatte:orientation:options:)`](depthblureffectfilter(for_disparityimage_portraiteffectsmatte_orientation_options_)~27a314.md) — Create a [`CIFilter`](../cifilter-swift.class.md) instance for the supplied image data that can be used to apply a depth blur effect created with the supplied auxiliary images.
- [`depthBlurEffectFilter(forImageData:options:)`](depthblureffectfilter(forimagedata_options_)~0a3d57.md) — Create a [`CIFilter`](../cifilter-swift.class.md) instance for the supplied image data that can be used to apply a depth blur effect.
