---
title: "colorAbsoluteDifference()"
path: /documentation/coreimage/cifilter-swift.class/colorabsolutedifference()
url: https://developer.apple.com/documentation/coreimage/cifilter-swift.class/colorabsolutedifference()
kind: method
module: Core Image
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+"
---

# colorAbsoluteDifference()

*Type Method*

Calculates the absolute difference between each color component in the input images.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+

```swift
class func colorAbsoluteDifference() -> any CIFilter & CIColorAbsoluteDifference
```

## Return Value

An image containing the absolute color difference between the two input images.

## Discussion

This method applies the color absolute difference filter to an image. This filter calculates the absolute color difference of the red, green, and blue values between the two input images. The alpha channel is the product of the alpha channels from the two input images.

The absolute difference filter uses the following properties:

- **`inputImage`**: The first [`CIImage`](../ciimage.md) for differencing.
- **`inputImage2`**: The second [`CIImage`](../ciimage.md) for differencing.

The following code creates a filter that results in the color difference between two images:

```swift
func colorAbsolute(inputImage: CIImage, inputImage2: CIImage) -> CIImage {
    let filter = CIFilter.colorAbsoluteDifference()
    filter.inputImage = inputImage
    filter.inputImage2 = inputImage2
    return filter.outputImage!
}
```

![Three images arranged with two images on the left and an image on the right. The top left image is a solid green color, and the bottom left image is a single palm tree with a clear sky. The right image shows the result of applying the color absolute difference filter to the two images on the left. The palm tree is now highlighted against the background.](https://developer.apple.com/images/com.apple.coreimage/media-4332166@2x.png)

## See Also

### Filters

- [`colorClamp()`](colorclamp().md) — Alters the colors in an image based on color components.
- [`colorControls()`](colorcontrols().md) — Alters the brightness, contrast, and saturation of an image’s colors.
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
