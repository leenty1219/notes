---
title: "hexagonalPixellate()"
path: /documentation/coreimage/cifilter-swift.class/hexagonalpixellate()
url: https://developer.apple.com/documentation/coreimage/cifilter-swift.class/hexagonalpixellate()
kind: method
module: Core Image
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+"
---

# hexagonalPixellate()

*Type Method*

Creates an image made of a series of colorful hexagons.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+

```swift
class func hexagonalPixellate() -> any CIFilter & CIHexagonalPixellate
```

## Return Value

The modified image.

## Discussion

This method applies the hexagonal pixelate filter to an image. The effect creates an image containing colored hexagons.

The hexagonal pixelate filter uses the following properties:

- **`inputImage`**: An image with the type [`CIImage`](../ciimage.md).
- **`center`**: A set of coordinates marking the center of the image as a [`CGPoint`](../../corefoundation/cgpoint.md).
- **`scale`**: A `float` representing the scale of the hexagons as an [`NSNumber`](../../foundation/nsnumber.md).

The following code creates a filter that results in an image made up of hexagons:

```swift
func hexagonalPixelate (inputImage: CIImage) -> CIImage {
    let hexagonalPixelateFilter = CIFilter.hexagonalPixellate()
    hexagonalPixelateFilter.inputImage = inputImage
    hexagonalPixelateFilter.center = CGPoint(x: 2016, y: 1512)
    hexagonalPixelateFilter.scale = 50
    return hexagonalPixelateFilter.outputImage!
}
```

![Two pictures of a pink flower surrounded by foliage. The photo on the left shows a single flower photographed close up, in focus, with good light and no effects. In the photo on the right, the hexagonal pixelate filter is applied, resulting in a distorted image made of hexagons with less detail visible.](https://developer.apple.com/images/com.apple.coreimage/media-3600003@2x.png)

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
