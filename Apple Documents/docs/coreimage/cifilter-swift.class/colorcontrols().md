---
title: "colorControls()"
path: /documentation/coreimage/cifilter-swift.class/colorcontrols()
url: https://developer.apple.com/documentation/coreimage/cifilter-swift.class/colorcontrols()
kind: method
module: Core Image
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+"
---

# colorControls()

*Type Method*

Alters the brightness, contrast, and saturation of an image’s colors.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+

```swift
class func colorControls() -> any CIFilter & CIColorControls
```

## Return Value

The modified image.

## Discussion

This method applies the color controls filter to an image. The effect calculates saturation by linearly interpolating between a grayscale image with a saturation of `0.0` and the original image saturation of `1.0.`

The color controls filter uses the following properties:

- **`brightness`**: A `float` representing the amount of brightness applied as a [`NSNumber`](../../foundation/nsnumber.md).
- **`contrast`**: A `float` `r`epresenting the amount of contrast applied as a [`NSNumber`](../../foundation/nsnumber.md).
- **`saturation`**: A float representing the amount of saturation applied as a [`NSNumber`](../../foundation/nsnumber.md).
- **`inputImage`**: An image with the type [`CIImage`](../ciimage.md).

The following code creates a filter that results in a darker image:

```swift
func colorControls(inputImage: CIImage) -> CIImage {
    let colorControlsFilter = CIFilter.colorControls()
    colorControlsFilter.inputImage = inputImage
    colorControlsFilter.brightness = -0.4
    colorControlsFilter.contrast = 1
    colorControlsFilter.saturation = 1
    return colorControlsFilter.outputImage!
}
```

![Two versions of a photograph side by side. The photo on the left shows a small bunch of flowers photographed close up, in focus, with good light and no effects. In the photo on the right, a color controls filter is applied, resulting in the image having darker colors and decreased brightness.](https://developer.apple.com/images/com.apple.coreimage/media-3545002@2x.png)

## See Also

### Filters

- [`colorAbsoluteDifference()`](colorabsolutedifference().md) — Calculates the absolute difference between each color component in the input images.
- [`colorClamp()`](colorclamp().md) — Alters the colors in an image based on color components.
- [`colorMatrix()`](colormatrix().md) — Alters the colors in an image based on vectors provided.
- [`colorPolynomial()`](colorpolynomial().md) — Alters an image’s colors.
- [`colorThreshold()`](colorthreshold().md) — Compares the red, green, and blue components of the input image to a threshold and sets them to 1 or 0.
- [`colorThresholdOtsu()`](colorthresholdotsu().md) — Compares the red, green, and blue components of the input image against a threshold calculated using Otsu’s algorithm.
- [`depthToDisparity()`](depthtodisparity().md) — Converts from an image containing depth data to an image containing disparity data.
- [`disparityToDepth()`](disparitytodepth().md) — Creates depth data from an image containing disparity data.
- [`exposureAdjust()`](exposureadjust().md) — Adjusts an image’s exposure.
- [`gammaAdjust()`](gammaadjust().md) — Alters an image’s transition between black and white.
- [`hueAdjust()`](hueadjust().md) — Modifies an image’s hue.
- [`linearToSRGBToneCurve()`](lineartosrgbtonecurve().md) — Alters an image’s color intensity.
- [`sRGBToneCurveToLinear()`](srgbtonecurvetolinear().md) — Converts the colors in an image from sRGB to linear.
- [`temperatureAndTint()`](temperatureandtint().md) — Alters an image’s temperature and tint.
- [`toneCurve()`](tonecurve().md) — Alters an image’s tone curve according to a series of data points.
