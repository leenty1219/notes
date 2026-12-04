---
title: "gammaAdjust()"
path: /documentation/coreimage/cifilter-swift.class/gammaadjust()
url: https://developer.apple.com/documentation/coreimage/cifilter-swift.class/gammaadjust()
kind: method
module: Core Image
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+"
---

# gammaAdjust()

*Type Method*

Alters an image’s transition between black and white.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+

```swift
class func gammaAdjust() -> any CIFilter & CIGammaAdjust
```

## Return Value

The modified image.

## Discussion

This method applies the gamma-adjust filter to an image. The effect adjusts the image’s mid-tone brightness. This filter is typically used to compensate for distortion caused by displays.

The gamma-adjust filter uses the following properties:

- **`inputImage`**: An image with the type [`CIImage`](../ciimage.md).

The following code creates a filter that adds darker colors to the input image:

```swift
func gammaAdjust(inputImage: CIImage) -> CIImage {
    let gammaAdjustFilter = CIFilter.gammaAdjust()
    gammaAdjustFilter.inputImage = inputImage
    gammaAdjustFilter.power = 4
    return gammaAdjustFilter.outputImage!
}
```

![Two versions of a photograph side by side. The photo on the left shows a small bunch of flowers photographed close up, in focus, with good light and no effects. In the photo on the right, a gamma adjust filter is applied, resulting in a darker image.](https://developer.apple.com/images/com.apple.coreimage/media-3545006@2x.png)

## See Also

### Filters

- [`colorAbsoluteDifference()`](colorabsolutedifference().md) — Calculates the absolute difference between each color component in the input images.
- [`colorClamp()`](colorclamp().md) — Alters the colors in an image based on color components.
- [`colorControls()`](colorcontrols().md) — Alters the brightness, contrast, and saturation of an image’s colors.
- [`colorMatrix()`](colormatrix().md) — Alters the colors in an image based on vectors provided.
- [`colorPolynomial()`](colorpolynomial().md) — Alters an image’s colors.
- [`colorThreshold()`](colorthreshold().md) — Compares the red, green, and blue components of the input image to a threshold and sets them to 1 or 0.
- [`colorThresholdOtsu()`](colorthresholdotsu().md) — Compares the red, green, and blue components of the input image against a threshold calculated using Otsu’s algorithm.
- [`depthToDisparity()`](depthtodisparity().md) — Converts from an image containing depth data to an image containing disparity data.
- [`disparityToDepth()`](disparitytodepth().md) — Creates depth data from an image containing disparity data.
- [`exposureAdjust()`](exposureadjust().md) — Adjusts an image’s exposure.
- [`hueAdjust()`](hueadjust().md) — Modifies an image’s hue.
- [`linearToSRGBToneCurve()`](lineartosrgbtonecurve().md) — Alters an image’s color intensity.
- [`sRGBToneCurveToLinear()`](srgbtonecurvetolinear().md) — Converts the colors in an image from sRGB to linear.
- [`temperatureAndTint()`](temperatureandtint().md) — Alters an image’s temperature and tint.
- [`toneCurve()`](tonecurve().md) — Alters an image’s tone curve according to a series of data points.
