---
title: "lanczosScaleTransform()"
path: /documentation/coreimage/cifilter-swift.class/lanczosscaletransform()
url: https://developer.apple.com/documentation/coreimage/cifilter-swift.class/lanczosscaletransform()
kind: method
module: Core Image
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+"
---

# lanczosScaleTransform()

*Type Method*

Creates a high-quality, scaled version of a source image.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+

```swift
class func lanczosScaleTransform() -> any CIFilter & CILanczosScaleTransform
```

## Return Value

The adjusted image.

## Mentioned in

- [Processing an Image Using Built-in Filters](../processing-an-image-using-built-in-filters.md)

## Discussion

This method applies the Lanczos scale transform filter to an image. The effect creates the output image by scaling the input image based on the scale and aspect ratio properties provided.

The Lanczos scale filter uses the following properties:

- **`inputImage`**: An image with the type [`CIImage`](../ciimage.md).
- **`scale`**: A `float` representing the scaling factor used on the image as an [`NSNumber`](../../foundation/nsnumber.md). Values less than `1.0` scale down the images. Values greater than `1.0` scale up the image.
- **`aspectRatio`**: A `float` representing the additional horizontal scaling factor used on the image as an [`NSNumber`](../../foundation/nsnumber.md).

The following code creates a filter that results in a smaller scaled image with high quality:

```swift
func lanczosScale(inputImage: CIImage) -> CIImage {    
    let lanczosScaleFilter = CIFilter.lanczosScaleTransform()
    lanczosScaleFilter.inputImage = inputImage
    lanczosScaleFilter.scale =  0.3
    lanczosScaleFilter.aspectRatio = 1
    return lanczosScaleFilter.outputImage!
}
```

![Two photographs of a large building on the corner of an intersection. The building has small windows and is made of a brick structure. The photo on the left has no modifications to size or color. In the photo on the right, a Lanczos scale transform filter is applied, resulting in a scaled-down or smaller image.](https://developer.apple.com/images/com.apple.coreimage/media-3582221@2x.png)

## See Also

### Filters

- [`bicubicScaleTransform()`](bicubicscaletransform().md) — Produces a high-quality scaled version of an image.
- [`edgePreserveUpsample()`](edgepreserveupsample().md) — Creates a high-quality upscaled image.
- [`keystoneCorrectionCombined()`](keystonecorrectioncombined().md) — Adjusts the image vertically and horizontally to remove distortion.
- [`keystoneCorrectionHorizontal()`](keystonecorrectionhorizontal().md) — Horizontally adjusts an image to remove distortion.
- [`keystoneCorrectionVertical()`](keystonecorrectionvertical().md) — Vertically adjusts an image to remove distortion.
- [`perspectiveCorrection()`](perspectivecorrection().md) — Transforms an image’s perspective.
- [`perspectiveRotate()`](perspectiverotate().md) — Rotates an image in a 3D space.
- [`perspectiveTransform()`](perspectivetransform().md) — Alters an image’s geometry to adjust the perspective.
- [`perspectiveTransformWithExtent()`](perspectivetransformwithextent().md) — Alters an image’s geometry to adjust the perspective while applying constraints.
- [`straighten()`](straighten().md) — Rotates and crops an image.
