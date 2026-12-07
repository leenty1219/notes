---
title: "spotColor()"
path: /documentation/coreimage/cifilter-swift.class/spotcolor()
url: https://developer.apple.com/documentation/coreimage/cifilter-swift.class/spotcolor()
kind: method
module: Core Image
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+"
---

# spotColor()

*Type Method*

Replaces colors of an image with specifed colors.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+

```swift
class func spotColor() -> any CIFilter & CISpotColor
```

## Return Value

The modified image.

## Discussion

This method applies the spot color filter to an image. The effect replaces one or more of the color ranges of the input image with properties.

The spot color filter uses the following properties:

- **`inputImage`**: An image with the type [`CIImage`](../ciimage.md).
- **`centerColor1`**: A [`CIColor`](../cicolor.md) representing the median value of the first color to be replaced.
- **`centerColor2`**: A [`CIColor`](../cicolor.md) representing the median value of the second color to be replaced.
- **`centerColor3`**: A [`CIColor`](../cicolor.md) representing the median value of the third color to be replaced.
- **`replacementColor1`**: A [`CIColor`](../cicolor.md) to replace the first color.
- **`replacementColor2`**: A [`CIColor`](../cicolor.md) to replace the second color.
- **`replacementColor3`**: A [`CIColor`](../cicolor.md) to replace the third color.
- **`closeness1`**: A `float` representing how closely the first center color must match before it’s replaced.
- **`closeness2`**: A `float` representing how closely the second center color must match before it’s replaced.
- **`closeness3`**: A `float` representing how closely the third center color must match before it’s replaced.
- **`contrast1`**: A `float` representing the contrast of the first replacement color as an [`NSNumber`](../../foundation/nsnumber.md).
- **`contrast2`**: A `float` representing the contrast of the second replacement color as an [`NSNumber`](../../foundation/nsnumber.md).
- **`contrast3`**: A `float` representing the contrast of the third replacement color as an [`NSNumber`](../../foundation/nsnumber.md).

The following code creates a filter that replaces the colors of the input image with the specified colors:

```swift
func spotColor(inputImage: CIImage) -> CIImage {
    let spotColorFilter = CIFilter.spotColor()
    spotColorFilter.inputImage = inputImage
    spotColorFilter.centerColor1 = .red
    spotColorFilter.replacementColor1 = .green
    spotColorFilter.closeness1 = 5
    spotColorFilter.contrast1 = 1
    return spotColorFilter.outputImage!
}
```

![Two pictures of a pink flower surrounded by foliage. The photo on the left has no modifications to color. In the photo on the right, a spot color filter is applied, resulting in less color in the image with the center flower becoming brown and the foliage becoming a solid light green.](https://developer.apple.com/images/com.apple.coreimage/media-3600008@2x.png)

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
