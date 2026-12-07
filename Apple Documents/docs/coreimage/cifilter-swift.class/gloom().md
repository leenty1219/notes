---
title: "gloom()"
path: /documentation/coreimage/cifilter-swift.class/gloom()
url: https://developer.apple.com/documentation/coreimage/cifilter-swift.class/gloom()
kind: method
module: Core Image
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+"
---

# gloom()

*Type Method*

Adjusts an image’s color by applying a gloom filter.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+

```swift
class func gloom() -> any CIFilter & CIGloom
```

## Return Value

The modified image.

## Mentioned in

- [Processing an Image Using Built-in Filters](../processing-an-image-using-built-in-filters.md)

## Discussion

This method applies the gloom filter to an image. The effect reduces the highlights of the image resulting in the image looking dull.

The gloom filter uses the following properties:

- **`inputImage`**: An image with the type [`CIImage`](../ciimage.md).
- **radius**: A `float` representing the area of effect as an [`NSNumber`](../../foundation/nsnumber.md).
- **intensity**: A `float` representing the desired strength of the effect as an [`NSNumber`](../../foundation/nsnumber.md).

The following code creates a filter that results in a darker image with a slight blur:

```swift
func gloom(inputImage: CIImage) -> CIImage {
    let gloomFilter = CIFilter.gloom()
    gloomFilter.inputImage = inputImage
    gloomFilter.radius = 3
    gloomFilter.intensity = 10
    return gloomFilter.outputImage!
}
```

![Two pictures of a pink flower surrounded by foliage. The photo on the left shows a single flower photographed close up, in focus, with good light and no effects. In the photo on the right, the gloom filter is applied, resulting in the foliage in the background becoming darker and the image having a slight blur.](https://developer.apple.com/images/com.apple.coreimage/media-3599998@2x.png)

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
- [`heightFieldFromMask()`](heightfieldfrommask().md) — Creates a realistic shaded height-field image.
- [`hexagonalPixellate()`](hexagonalpixellate().md) — Creates an image made of a series of colorful hexagons.
