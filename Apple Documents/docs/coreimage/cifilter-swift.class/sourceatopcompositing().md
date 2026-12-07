---
title: "sourceAtopCompositing()"
path: /documentation/coreimage/cifilter-swift.class/sourceatopcompositing()
url: https://developer.apple.com/documentation/coreimage/cifilter-swift.class/sourceatopcompositing()
kind: method
module: Core Image
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+"
---

# sourceAtopCompositing()

*Type Method*

Overlaps two images to create one cropped image.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+

```swift
class func sourceAtopCompositing() -> any CIFilter & CICompositeOperation
```

## Return Value

The modified image.

## Discussion

This method applies the source-atop compositing filter to an image. The effect creates the result by overlaying the input image over the background image. The filter then removes the area that doesn’t overlap with the background image.

The source-atop compositing filter uses the following properties:

- **`inputImage`**: An image with the type [`CIImage`](../ciimage.md).
- **`backgroundImage`**: An image with the type [`CIImage`](../ciimage.md).

The following code creates a filter that results in an output image that shows the background image with the portion of the input image that overlaps it:

```swift
func sourceAtopCompositing(inputImage: CIImage, backgroundImage: CIImage) -> CIImage {
    let colorBlendFilter = CIFilter.sourceAtopCompositing()
    colorBlendFilter.inputImage = inputImage
    colorBlendFilter.backgroundImage = backgroundImage
    return colorBlendFilter.outputImage!
}
```

![The image on the top left shows a beach with multiple palm trees and a rainbow arching across the blue sky.  The image below is a gradient image displaying a gradual color shift from purple to a dark orange. The image on the right shows the output from applying a source-atop compositing filter. The result displays the overlapping area of the gradient image showing on the beach photo with no changes to color in either image.](https://developer.apple.com/images/com.apple.coreimage/media-3546396@2x.png)

## See Also

### Filters

- [`additionCompositing()`](additioncompositing().md) — Blends colors from two images by addition.
- [`colorBlendMode()`](colorblendmode().md) — Blends color from two images using the luminance values from the background image and the hue and saturation values from the input image.
- [`colorBurnBlendMode()`](colorburnblendmode().md) — Blends color from two images while darkening the image.
- [`colorDodgeBlendMode()`](colordodgeblendmode().md) — Blends color from two images using dodging.
- [`darkenBlendMode()`](darkenblendmode().md) — Blends colors from two images while darkening lighter pixels.
- [`differenceBlendMode()`](differenceblendmode().md) — Subtracts color values to blend colors.
- [`divideBlendMode()`](divideblendmode().md) — Divides color values to blend colors.
- [`exclusionBlendMode()`](exclusionblendmode().md) — Subtracts color values to blend colors with less contrast.
- [`hardLightBlendMode()`](hardlightblendmode().md) — Blends colors of two images by screening and multiplying.
- [`hueBlendMode()`](hueblendmode().md) — Blends colors of two images by computing the sum of image color values.
- [`lightenBlendMode()`](lightenblendmode().md) — Blends colors from two images by brightening colors.
- [`linearBurnBlendMode()`](linearburnblendmode().md) — Blends color from two images while increasing contrast.
- [`linearDodgeBlendMode()`](lineardodgeblendmode().md) — Blends colors of two images with dodging.
- [`linearLightBlendMode()`](linearlightblendmode().md) — A combination of linear burn and linear dodge blend modes.
- [`luminosityBlendMode()`](luminosityblendmode().md) — Blends color from two images by calculating the color, hue, and saturation.
