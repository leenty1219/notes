---
title: "straighten()"
path: /documentation/coreimage/cifilter-swift.class/straighten()
url: https://developer.apple.com/documentation/coreimage/cifilter-swift.class/straighten()
kind: method
module: Core Image
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+"
---

# straighten()

*Type Method*

Rotates and crops an image.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+

```swift
class func straighten() -> any CIFilter & CIStraighten
```

## Return Value

The adjusted image.

## Discussion

This method applies the straighten filter to an image. The effect rotates the image based on the `angle` property while cropping and scaling the image to remain the same size as the original image.

The straighten filter uses the following properties:

- **`inputImage`**: An image with the type [`CIImage`](../ciimage.md).
- **`angle`**: A `float` representing the angle to rotate the image as an [`NSNumber`](../../foundation/nsnumber.md).

The following code creates a filter that rotates the image 135 degrees:

```swift
func straighten(inputImage: CIImage) -> CIImage {
    let straightenFilter = CIFilter.straighten()
    straightenFilter.inputImage = inputImage
    straightenFilter.angle = 135
    return straightenFilter.outputImage!
}
```

![Two photographs of a large building on the corner of an intersection. The building has small windows and is made of a brick structure. The photo on the left has no modifications to size or color. In the photo on the right, a straighten filter is applied, resulting in the image becoming rotated and appearing upside down.](https://developer.apple.com/images/com.apple.coreimage/media-3582229@2x.png)

## See Also

### Filters

- [`bicubicScaleTransform()`](bicubicscaletransform().md) — Produces a high-quality scaled version of an image.
- [`edgePreserveUpsample()`](edgepreserveupsample().md) — Creates a high-quality upscaled image.
- [`keystoneCorrectionCombined()`](keystonecorrectioncombined().md) — Adjusts the image vertically and horizontally to remove distortion.
- [`keystoneCorrectionHorizontal()`](keystonecorrectionhorizontal().md) — Horizontally adjusts an image to remove distortion.
- [`keystoneCorrectionVertical()`](keystonecorrectionvertical().md) — Vertically adjusts an image to remove distortion.
- [`lanczosScaleTransform()`](lanczosscaletransform().md) — Creates a high-quality, scaled version of a source image.
- [`perspectiveCorrection()`](perspectivecorrection().md) — Transforms an image’s perspective.
- [`perspectiveRotate()`](perspectiverotate().md) — Rotates an image in a 3D space.
- [`perspectiveTransform()`](perspectivetransform().md) — Alters an image’s geometry to adjust the perspective.
- [`perspectiveTransformWithExtent()`](perspectivetransformwithextent().md) — Alters an image’s geometry to adjust the perspective while applying constraints.
