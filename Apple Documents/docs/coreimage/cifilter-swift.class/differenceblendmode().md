---
title: "differenceBlendMode()"
path: /documentation/coreimage/cifilter-swift.class/differenceblendmode()
url: https://developer.apple.com/documentation/coreimage/cifilter-swift.class/differenceblendmode()
kind: method
module: Core Image
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+"
---

# differenceBlendMode()

*Type Method*

Subtracts color values to blend colors.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+

```swift
class func differenceBlendMode() -> any CIFilter & CICompositeOperation
```

## Return Value

The modified image.

## Discussion

This method applies the difference-blend mode filter to an image. The effect calculates the brightness value for both images and subtracts the smaller value, resulting in a slightly darker image. This effect doesn’t modify images that are black.

The difference-blend mode filter uses the following properties:

- **`inputImage`**: An image with the type [`CIImage`](../ciimage.md).
- **`backgroundImage`**: An image with the type [`CIImage`](../ciimage.md).

The following code creates a filter that blends colors in the background image and input image:

```swift
func differenceBlendMode(inputImage: CIImage, backgroundImage: CIImage) -> CIImage {
    let colorBlendFilter = CIFilter.differenceBlendMode()
    colorBlendFilter.inputImage = inputImage
    colorBlendFilter.backgroundImage = backgroundImage
    return colorBlendFilter.outputImage!
}
```

![The image on the top left shows a beach with multiple palm trees and a rainbow arching across the blue sky.  The image below is a gradient image displaying a gradual color shift from purple to a dark orange. The image on the right shows the output from applying a difference-blend mode filter. This displays colors from both images with the clarity and brightness from the beach rainbow image.](https://developer.apple.com/images/com.apple.coreimage/media-3546397@2x.png)

## See Also

### Filters

- [`additionCompositing()`](additioncompositing().md) — Blends colors from two images by addition.
- [`colorBlendMode()`](colorblendmode().md) — Blends color from two images using the luminance values from the background image and the hue and saturation values from the input image.
- [`colorBurnBlendMode()`](colorburnblendmode().md) — Blends color from two images while darkening the image.
- [`colorDodgeBlendMode()`](colordodgeblendmode().md) — Blends color from two images using dodging.
- [`darkenBlendMode()`](darkenblendmode().md) — Blends colors from two images while darkening lighter pixels.
- [`divideBlendMode()`](divideblendmode().md) — Divides color values to blend colors.
- [`exclusionBlendMode()`](exclusionblendmode().md) — Subtracts color values to blend colors with less contrast.
- [`hardLightBlendMode()`](hardlightblendmode().md) — Blends colors of two images by screening and multiplying.
- [`hueBlendMode()`](hueblendmode().md) — Blends colors of two images by computing the sum of image color values.
- [`lightenBlendMode()`](lightenblendmode().md) — Blends colors from two images by brightening colors.
- [`linearBurnBlendMode()`](linearburnblendmode().md) — Blends color from two images while increasing contrast.
- [`linearDodgeBlendMode()`](lineardodgeblendmode().md) — Blends colors of two images with dodging.
- [`linearLightBlendMode()`](linearlightblendmode().md) — A combination of linear burn and linear dodge blend modes.
- [`luminosityBlendMode()`](luminosityblendmode().md) — Blends color from two images by calculating the color, hue, and saturation.
- [`minimumCompositing()`](minimumcompositing().md) — Blends colors from two images by computing minimum values.
