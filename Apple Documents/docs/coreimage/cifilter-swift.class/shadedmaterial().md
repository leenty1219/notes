---
title: "shadedMaterial()"
path: /documentation/coreimage/cifilter-swift.class/shadedmaterial()
url: https://developer.apple.com/documentation/coreimage/cifilter-swift.class/shadedmaterial()
kind: method
module: Core Image
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+"
---

# shadedMaterial()

*Type Method*

Creates a shaded image from a height-field image.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+

```swift
class func shadedMaterial() -> any CIFilter & CIShadedMaterial
```

## Return Value

The modified image.

## Discussion

This method applies the shaded material filter to an image. The effect produces a shaded image from a height-field image. Areas of the height field image that have a darker shaded area produce a stronger effect. You can combine the filter with [`CIHeightFieldFromMask`](../ciheightfieldfrommask.md) to produce quick shadings of masks, such as text.

The shaded material filter uses the following properties:

- **`inputImage`**: An image with the type [`CIImage`](../ciimage.md).
- **`shadingImage`**: An image representing the color shading effect with type [`CIImage`](../ciimage.md).
- **`scale`**: A `float` representing the strength of effect as an [`NSNumber`](../../foundation/nsnumber.md).

The following code creates a filter that results in an image containing glossy text by applying the shading image.

```swift
func shadowMaterial(inputImage: CIImage, shadeImage: CIImage) -> CIImage {
    let shadowMaterialFilter = CIFilter.shadedMaterial()
    shadowMaterialFilter.inputImage = inputImage
    shadowMaterialFilter.shadingImage = shadeImage
    shadowMaterialFilter.scale = 10
    return shadowMaterialFilter.outputImage!
}
```

![Three pictures side by side. The first photo on the left is a black image with the text Core Image in the center with the shading detail inside the white text. The center photograph of a colorful sphere. In the photo on the right, a shaded material filter is applied, resulting in the color from the center image being overlaid onto the text, creating a shiny effect on the text and giving the image the effect of becoming three-dimensional.](https://developer.apple.com/images/com.apple.coreimage/media-3600005@2x.png)

## See Also

### Filters

- [`blendWithAlphaMask()`](blendwithalphamask().md) — Blends two images by using an alpha mask image.
- [`blendWithBlueMask()`](blendwithbluemask().md) — Blends two images by using a blue mask image.
- [`blendWithMask()`](blendwithmask().md) — Blends two images by using a mask image.
- [`blendWithRedMask()`](blendwithredmask().md) — Blends two images by using a red mask image.
- [`bloom()`](bloom().md) — Adjusts an image’s colors by applying a blur effect.
- [`cannyEdgeDetector()`](cannyedgedetector().md) — Applies the Canny edge-detection algorithm to an image.
- [`comicEffect()`](comiceffect().md) — Creates an image with a comic book effect.
- [`coreMLModel()`](coremlmodel().md) — Filters an image with a Core ML model.
- [`crystallize()`](crystallize().md) — Creates an image made with a series of colorful polygons.
- [`depthOfField()`](depthoffield().md) — Simulates a depth of field effect.
- [`edges()`](edges().md) — Hilghlights edges of objects found within an image.
- [`edgeWork()`](edgework().md) — Produces a black-and-white image that looks similar to a woodblock print.
- [`gaborGradients()`](gaborgradients().md) — Highlights textures in an image.
- [`gloom()`](gloom().md) — Adjusts an image’s color by applying a gloom filter.
- [`heightFieldFromMask()`](heightfieldfrommask().md) — Creates a realistic shaded height-field image.
