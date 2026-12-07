---
title: "vividLightBlendMode()"
path: /documentation/coreimage/cifilter-swift.class/vividlightblendmode()
url: https://developer.apple.com/documentation/coreimage/cifilter-swift.class/vividlightblendmode()
kind: method
module: Core Image
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# vividLightBlendMode()

*Type Method*

A combination of color-burn and color-dodge blend modes.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```swift
class func vividLightBlendMode() -> any CIFilter & CICompositeOperation
```

## Return Value

The blended image as a [`CIImage`](../ciimage.md).

## Discussion

The vivid-light blend mode combines the color-dodge and color-burn blend modes (rescaled so that neutral colors become middle gray). If the input Images values are lighter than middle gray, the filter uses dodge; for darker values, the filter uses burn.

- **`inputImage`**: A [`CIImage`](../ciimage.md) containing the input image.
- **`backgroundImage`**: A [`CIImage`](../ciimage.md) containing the background image.

The following code sample applies the vivid-light blend mode filter to two images:

```swift
func vividLightBlendMode(inputImage: CIImage, backgroundImage: CIImage) -> CIImage {
    let filter = CIFilter.vividLightBlendMode()
    filter.inputImage = inputImage
    filter.backgroundImage = backgroundImage
    return filter.outputImage!
}
```

![Two images arranged vertically on the left and a third image on the right. The top left image contains a photograph of a vineyard. The lower third of the image contains gravel with a deep shadow in the foreground. The image on the bottom left is a closeup photograph of a cactus. The image on the right shows the result of applying the vivid-light blend mode filter.](https://developer.apple.com/images/com.apple.coreimage/media-4407307@2x.png)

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
