---
title: "colorThresholdOtsu()"
path: /documentation/coreimage/cifilter-swift.class/colorthresholdotsu()
url: https://developer.apple.com/documentation/coreimage/cifilter-swift.class/colorthresholdotsu()
kind: method
module: Core Image
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+"
---

# colorThresholdOtsu()

*Type Method*

Compares the red, green, and blue components of the input image against a threshold calculated using Otsu’s algorithm.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+

```swift
class func colorThresholdOtsu() -> any CIFilter & CIColorThresholdOtsu
```

## Return Value

An image containing pixels with color components that are either 1 or 0.

## Discussion

The filter applies Otsu’s algorithm to the reg, green, and blue color components. The filter uses these thresholds to set the color to components to 1 or 0. The alpha component remains unchanged.

The color threshold Otsu filter uses the following property:

- **`inputImage`**: An image with the type [`CIImage`](../ciimage.md).

The following code creates a filter that results in an image where each color component is either 1 or 0:

```swift
func colorThresholdOTSU(inputImage: CIImage) -> CIImage {
    let filter = CIFilter.colorThresholdOtsu()
    filter.inputImage = inputImage
    return filter.outputImage!
}
```

![Two images arranged horizontally. The left image contains a photograph of a modern building with light colored concrete set against a clear sky. The image on the right shows the result of applying the color threshold Otsu filter. The light colored concrete is now set to bright white and the sky is set to fully saturated blue. ](https://developer.apple.com/images/com.apple.coreimage/media-4407336@2x.png)

## See Also

### Filters

- [`colorAbsoluteDifference()`](colorabsolutedifference().md) — Calculates the absolute difference between each color component in the input images.
- [`colorClamp()`](colorclamp().md) — Alters the colors in an image based on color components.
- [`colorControls()`](colorcontrols().md) — Alters the brightness, contrast, and saturation of an image’s colors.
- [`colorMatrix()`](colormatrix().md) — Alters the colors in an image based on vectors provided.
- [`colorPolynomial()`](colorpolynomial().md) — Alters an image’s colors.
- [`colorThreshold()`](colorthreshold().md) — Compares the red, green, and blue components of the input image to a threshold and sets them to 1 or 0.
- [`depthToDisparity()`](depthtodisparity().md) — Converts from an image containing depth data to an image containing disparity data.
- [`disparityToDepth()`](disparitytodepth().md) — Creates depth data from an image containing disparity data.
- [`exposureAdjust()`](exposureadjust().md) — Adjusts an image’s exposure.
- [`gammaAdjust()`](gammaadjust().md) — Alters an image’s transition between black and white.
- [`hueAdjust()`](hueadjust().md) — Modifies an image’s hue.
- [`linearToSRGBToneCurve()`](lineartosrgbtonecurve().md) — Alters an image’s color intensity.
- [`sRGBToneCurveToLinear()`](srgbtonecurvetolinear().md) — Converts the colors in an image from sRGB to linear.
- [`temperatureAndTint()`](temperatureandtint().md) — Alters an image’s temperature and tint.
- [`toneCurve()`](tonecurve().md) — Alters an image’s tone curve according to a series of data points.
