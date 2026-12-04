---
title: "personSegmentation()"
path: /documentation/coreimage/cifilter-swift.class/personsegmentation()
url: https://developer.apple.com/documentation/coreimage/cifilter-swift.class/personsegmentation()
kind: method
module: Core Image
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# personSegmentation()

*Type Method*

Creates a mask where red pixels indicate areas of the image that are likely to contain a person.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```swift
class func personSegmentation() -> any CIFilter & CIPersonSegmentation
```

## Return Value

A [`CIImage`](../ciimage.md) containing the mask.

## Discussion

The person-segmentation filter creates a mask that contains red pixels in the areas of the input image that are likely to contain people.

The person-segmentation filter takes the following properties:

- **`inputIImage`**: A [`CIImage`](../ciimage.md) containing the image to segment.
- **`qualityLevel`**: The size and quality of the resulting segmentation mask. 0 is accurate, `1` is balanced, and `2` is fast.

The following code applies the person-segmentation filter to an image:

```swift
func personSegmentation(inputImage: CIImage) -> CIImage {
    let personSegmentationFilter = CIFilter.personSegmentation()
    personSegmentationFilter.inputImage = inputImage
    personSegmentationFilter.qualityLevel = 0
    return personSegmentationFilter.outputImage!
}

```

![An illustration of two images, side-by-side. The original image, on the left, contains a single individual against a background of a field, trees, and buildings. The other image, on the right, shows the individual after segmentation. The background is all set to black and the pixels that make up the individual are all set to red.](https://developer.apple.com/images/com.apple.coreimage/media-4407311@2x.png)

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
