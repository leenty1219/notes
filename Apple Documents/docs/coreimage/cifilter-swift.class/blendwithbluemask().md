---
title: "blendWithBlueMask()"
path: /documentation/coreimage/cifilter-swift.class/blendwithbluemask()
url: https://developer.apple.com/documentation/coreimage/cifilter-swift.class/blendwithbluemask()
kind: method
module: Core Image
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+"
---

# blendWithBlueMask()

*Type Method*

Blends two images by using a blue mask image.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+

```swift
class func blendWithBlueMask() -> any CIFilter & CIBlendWithMask
```

## Return Value

The modified image.

## Discussion

This method applies the blend with blue mask filter to an image. The effect uses values from the blue mask image to interpolate between the input and background images. The mask image is made of shades of blue that define the strength of the interpolation from zero (where the mask image is black) to the specified `radius` (where the mask image is blue).

The blend with blue mask filter uses the following properties:

- **`inputImage`**: An image with the type [`CIImage`](../ciimage.md).
- **`maskImage`**: An image that masks an area on the background image with the type [`CIImage`](../ciimage.md).
- **`backgroundImage`**: An image with the type [`CIImage`](../ciimage.md).

The following code creates a filter that results in the replacement of blue in the mask image with the detail of the input image:

```swift
func blendWithBlueMask(inputimage: CIImage, backgroundimage: CIImage, maskimage: CIImage) -> CIImage {
    let  blendWithBlueMaskFilter = CIFilter.blendWithBlueMask()
    blendWithBlueMaskFilter.inputImage = inputimage
    blendWithBlueMaskFilter.maskImage = maskimage
    blendWithBlueMaskFilter.backgroundImage = backgroundimage
    return blendWithBlueMaskFilter.outputImage!
}
```

![A set of four photographs with two stacked on the left and two side by side on the right. The top photo on the left is of the New York City skyline taken from across the river on an overcast day, with a single boat in the center of the image. The bottom photo on the left is of multiple colorful rocks with green moss covering them. The first photograph on the right is a transparent image with a five-point triangle, hexagon, circle and square filled with a gradient of dark blue to green. The second photograph on the right is a blend with a blue mask filter applied, resulting in the skyline photo with the detail of the moss-covered rocks showing in the area that is dark blue from the mask image.](https://developer.apple.com/images/com.apple.coreimage/media-3624592@2x.png)

## See Also

### Filters

- [`blendWithAlphaMask()`](blendwithalphamask().md) — Blends two images by using an alpha mask image.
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
- [`hexagonalPixellate()`](hexagonalpixellate().md) — Creates an image made of a series of colorful hexagons.
