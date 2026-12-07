---
title: "luminosityBlendMode()"
path: /documentation/coreimage/cifilter-swift.class/luminosityblendmode()
url: https://developer.apple.com/documentation/coreimage/cifilter-swift.class/luminosityblendmode()
kind: method
module: Core Image
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+"
---

# luminosityBlendMode()

*Type Method*

Blends color from two images by calculating the color, hue, and saturation.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+

```swift
class func luminosityBlendMode() -> any CIFilter & CICompositeOperation
```

## Return Value

The modified image.

## Discussion

This method applies the luminosity-blend mode filter to an image. The effect creates the output image by using the hue and saturation values of the background image while using the luminance values of the input image.

The luminosity-blend mode filter uses the following properties:

- **`inputImage`**: An image with the type [`CIImage`](../ciimage.md).
- **`backgroundImage`**: An image with the type [`CIImage`](../ciimage.md).

The following code creates a filter that results in the image having accurate gray colors while other colors are added from the background image:

```swift
func luminosityBlendMode(inputImage: CIImage, backgroundImage: CIImage) -> CIImage {
    let colorBlendFilter = CIFilter.luminosityBlendMode()
    colorBlendFilter.inputImage = inputImage
    colorBlendFilter.backgroundImage = backgroundImage
    return colorBlendFilter.outputImage!
}
```

![The image on the top left shows a beach with multiple palm trees and a rainbow arching across the blue sky.  The image below is a gradient image displaying a gradual color shift from purple to a dark orange. The image on the right shows the output from applying a luminosity-blend-mode filter. The result displays brightness of the beach image and the colors of the gradient image.](https://developer.apple.com/images/com.apple.coreimage/media-3546410@2x.png)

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
- [`minimumCompositing()`](minimumcompositing().md) — Blends colors from two images by computing minimum values.
