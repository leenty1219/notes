---
title: "additionCompositing()"
path: /documentation/coreimage/cifilter-swift.class/additioncompositing()
url: https://developer.apple.com/documentation/coreimage/cifilter-swift.class/additioncompositing()
kind: method
module: Core Image
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+"
---

# additionCompositing()

*Type Method*

Blends colors from two images by addition.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+

```swift
class func additionCompositing() -> any CIFilter & CICompositeOperation
```

## Return Value

The modified image.

## Mentioned in

- [Selectively Focusing on an Image](../selectively-focusing-on-an-image.md)

## Discussion

The filter calculates the sum of color components in the two input images to produce a brightening effect. People typically use this filter to add highlights and lens flares.

The addition compositing filter uses the following properties:

- **`inputImage`**: An image with the type [`CIImage`](../ciimage.md).
- **`backgroundImage`**: An image that the filter applies the effect on with the type [`CIImage`](../ciimage.md).

The following code creates a filter that combines the images’ colors to produce one image:

```swift
func additionCompositing(inputImage: CIImage, backgroundImage: CIImage) -> CIImage {
    let additionCompositeFilter = CIFilter.additionCompositing()
    additionCompositeFilter.inputImage = inputImage
    additionCompositeFilter.backgroundImage = backgroundImage
    return additionCompositeFilter.outputImage!
}
```

![The image on the top left shows a beach with multiple palm trees and a rainbow arching across the blue sky.  The image below is a gradient image displaying a gradual color shift from purple to a dark orange. The image on the right shows the output from applying the addition compositing filter. This displays a mix of colors from both images and is brighter.](https://developer.apple.com/images/com.apple.coreimage/media-3546408@2x.png)

## See Also

### Filters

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
- [`minimumCompositing()`](minimumcompositing().md) — Blends colors from two images by computing minimum values.
