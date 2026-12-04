---
title: "bloom()"
path: /documentation/coreimage/cifilter-swift.class/bloom()
url: https://developer.apple.com/documentation/coreimage/cifilter-swift.class/bloom()
kind: method
module: Core Image
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+"
---

# bloom()

*Type Method*

Adjusts an image’s colors by applying a blur effect.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+

```swift
class func bloom() -> any CIFilter & CIBloom
```

## Return Value

The modified image.

## Discussion

This method applies the bloom filter to an image. The effect softens edges and adds a slight blur effect.

The bloom filter uses the following properties:

- **`inputImage`**: An image with the type [`CIImage`](../ciimage.md).
- **`radius`**: A `float` representing the area of effect as an [`NSNumber`](../../foundation/nsnumber.md).
- **`intensity`**: A `float` representing the desired strength of the effect as an [`NSNumber`](../../foundation/nsnumber.md).

The following code creates a filter that results in a hazy effect on the image:

```swift
func bloom(inputImage: CIImage) -> CIImage {
    let bloomFilter = CIFilter.bloom()
    bloomFilter.inputImage = inputImage
    bloomFilter.radius = 10
    bloomFilter.intensity = 1
    return bloomFilter.outputImage!
}
```

![Two photographs of multiple sets of small purple flowers surrounded by other flowers and a blue sky. The photo on the left is clear and crisp. In the photo on the right, a bloom filter is applied and the image is brighter and looks slightly fuzzy or hazy.](https://developer.apple.com/images/com.apple.coreimage/media-3599995@2x.png)

## See Also

### Filters

- [`blendWithAlphaMask()`](blendwithalphamask().md) — Blends two images by using an alpha mask image.
- [`blendWithBlueMask()`](blendwithbluemask().md) — Blends two images by using a blue mask image.
- [`blendWithMask()`](blendwithmask().md) — Blends two images by using a mask image.
- [`blendWithRedMask()`](blendwithredmask().md) — Blends two images by using a red mask image.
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
