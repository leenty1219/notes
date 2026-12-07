---
title: "disparityToDepth()"
path: /documentation/coreimage/cifilter-swift.class/disparitytodepth()
url: https://developer.apple.com/documentation/coreimage/cifilter-swift.class/disparitytodepth()
kind: method
module: Core Image
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+"
---

# disparityToDepth()

*Type Method*

Creates depth data from an image containing disparity data.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+

```swift
class func disparityToDepth() -> any CIFilter & CIDisparityToDepth
```

## Return Value

The modified image.

## Discussion

The method generates the disparity-to-depth filter. The filter converts a depth data image to disparity data. You can combine with other filters to create more sophisticated images.

The disparity-to-depth filter uses the following property:

- **`inputImage`**: An image with the type [`CIImage`](../ciimage.md).

The following code creates a filter that generates a disparity depth map image:

```swift
func disparityToDepth(inputImage: CIImage) -> CIImage {
    let disparityToDepthFilter = CIFilter.disparityToDepth()
    disparityToDepthFilter.inputImage = inputImage
    return disparityToDepthFilter.outputImage!
}
```

![Two photographs of a small dog sitting on grass. The photo on the left shows the dog in the foreground with good light and a soft blur of the background. In the photo on the right, a disparity-to-depth filter is applied, resulting in a depth map created from the photo on the left. The dog in the photo and the ground are replaced with white, and the background is replaced with gray.](https://developer.apple.com/images/com.apple.coreimage/media-3598059@2x.png)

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
- [`exposureAdjust()`](exposureadjust().md) — Adjusts an image’s exposure.
- [`gammaAdjust()`](gammaadjust().md) — Alters an image’s transition between black and white.
- [`hueAdjust()`](hueadjust().md) — Modifies an image’s hue.
- [`linearToSRGBToneCurve()`](lineartosrgbtonecurve().md) — Alters an image’s color intensity.
- [`sRGBToneCurveToLinear()`](srgbtonecurvetolinear().md) — Converts the colors in an image from sRGB to linear.
- [`temperatureAndTint()`](temperatureandtint().md) — Alters an image’s temperature and tint.
- [`toneCurve()`](tonecurve().md) — Alters an image’s tone curve according to a series of data points.
