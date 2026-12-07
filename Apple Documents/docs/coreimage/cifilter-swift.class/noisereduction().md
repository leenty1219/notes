---
title: "noiseReduction()"
path: /documentation/coreimage/cifilter-swift.class/noisereduction()
url: https://developer.apple.com/documentation/coreimage/cifilter-swift.class/noisereduction()
kind: method
module: Core Image
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+"
---

# noiseReduction()

*Type Method*

Reduces noise by sharpening the edges of objects.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+

```swift
class func noiseReduction() -> any CIFilter & CINoiseReduction
```

## Return Value

The blurred image.

## Discussion

This method applies the noise reduction filter to an image. The effect calculates changes in luminance below the noise level and locally blurs the area. Values above the threshold are determined to be edges, and become sharpened.

The morphology noise reduction filter uses the following properties:

- **`noiseLevel`**: A `float` representing the amount of noise reduction as an [`NSNumber`](../../foundation/nsnumber.md).
- **`sharpness`**: A `float` representing the sharpness of the final image as an [`NSNumber`](../../foundation/nsnumber.md).
- **`inputImage`**: A [`CIImage`](../ciimage.md) representing the input image to apply the filter to.

The following code creates a filter that reduces noise in the input image:

```swift
    func noiseReduction(inputImage: CIImage) -> CIImage? {

        let noiseReductionfilter = CIFilter.noiseReduction()
        noiseReductionfilter.inputImage = inputImage
        noiseReductionfilter.noiseLevel = 0.2
        noiseReductionfilter.sharpness = 0.4
        return noiseReductionfilter.outputImage
    }
```

![Two photographs of a beach at sunset with multiple palm trees. The photo on the left is in focus. In the photo on the right, a noise reduction filter has been applied, and the edges of the objects such as the palm fronds have more sharpness and detail.](https://developer.apple.com/images/com.apple.coreimage/media-3544968@2x.png)

## See Also

### Filters

- [`bokehBlur()`](bokehblur().md) — Applies a bokeh effect to an image.
- [`boxBlur()`](boxblur().md) — Applies a square-shaped blur to an area of an image.
- [`discBlur()`](discblur().md) — Applies a circle-shaped blur to an area of an image.
- [`gaussianBlur()`](gaussianblur().md) — Blurs an image with a Gaussian distribution pattern.
- [`maskedVariableBlur()`](maskedvariableblur().md) — Blurs a specified portion of an image.
- [`median()`](median().md) — Calculates the median of an image to refine detail.
- [`morphologyGradient()`](morphologygradient().md) — Detects and highlights edges of objects.
- [`morphologyMaximum()`](morphologymaximum().md) — Blurs a circular area by enlarging contrasting pixels.
- [`morphologyMinimum()`](morphologyminimum().md) — Blurs a circular area by reducing contrasting pixels.
- [`morphologyRectangleMaximum()`](morphologyrectanglemaximum().md) — Blurs a rectangular area by enlarging contrasting pixels.
- [`morphologyRectangleMinimum()`](morphologyrectangleminimum().md) — Blurs a rectangular area by reducing contrasting pixels.
- [`motionBlur()`](motionblur().md) — Creates motion blur on an image.
- [`zoomBlur()`](zoomblur().md) — Creates a zoom blur centered around a single point on the image.
