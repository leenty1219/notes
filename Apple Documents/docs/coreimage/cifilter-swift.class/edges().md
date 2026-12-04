---
title: "edges()"
path: /documentation/coreimage/cifilter-swift.class/edges()
url: https://developer.apple.com/documentation/coreimage/cifilter-swift.class/edges()
kind: method
module: Core Image
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+"
---

# edges()

*Type Method*

Hilghlights edges of objects found within an image.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+

```swift
class func edges() -> any CIFilter & CIEdges
```

## Return Value

The modified image.

## Discussion

This method applies the edges filter to an image. The effect uses the `intensity` to compute and highlight edges of items within the image.

The edges filter uses the following property:

- **`inputImage`**: An image with the type [`CIImage`](../ciimage.md).
- **`intensity`**: A `float` representing the desired strength of the effect as an [`NSNumber`](../../foundation/nsnumber.md).

The following code creates a filter that results in a darker image with the edges of objects highlighted with the colors of the input image:

```swift
func edges(inputImage: CIImage) -> CIImage {
    let edgesFilter = CIFilter.edges()
    edgesFilter.inputImage = inputImage
    edgesFilter.intensity = 15
    return edgesFilter.outputImage!
}
```

![Two pictures of a pink flower surrounded by foliage. The photo on the left shows a single flower photographed close up, in focus, with good light and no effects. In the photo on the right, the edges filter is applied, resulting in an overall darker image while brightening the edges of the flowers and leaves.](https://developer.apple.com/images/com.apple.coreimage/media-3600007@2x.png)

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
- [`edgeWork()`](edgework().md) — Produces a black-and-white image that looks similar to a woodblock print.
- [`gaborGradients()`](gaborgradients().md) — Highlights textures in an image.
- [`gloom()`](gloom().md) — Adjusts an image’s color by applying a gloom filter.
- [`heightFieldFromMask()`](heightfieldfrommask().md) — Creates a realistic shaded height-field image.
- [`hexagonalPixellate()`](hexagonalpixellate().md) — Creates an image made of a series of colorful hexagons.
