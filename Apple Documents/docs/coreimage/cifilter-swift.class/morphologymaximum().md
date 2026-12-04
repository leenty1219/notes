---
title: "morphologyMaximum()"
path: /documentation/coreimage/cifilter-swift.class/morphologymaximum()
url: https://developer.apple.com/documentation/coreimage/cifilter-swift.class/morphologymaximum()
kind: method
module: Core Image
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+"
---

# morphologyMaximum()

*Type Method*

Blurs a circular area by enlarging contrasting pixels.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+

```swift
class func morphologyMaximum() -> any CIFilter & CIMorphologyMaximum
```

## Return Value

The blurred image.

## Discussion

This method applies the morphology maximum filter to an image. The effect targets a circular section of the image, calculating the median color values to find colors that make up more than half the working area. Using this calculation, the effect enlarges the pixels with contrasting colors to take up more of the working area. The effect is then repeated throughout the image.

The morphology maximum filter uses the following properties:

- **`radius`**: A `float` representing the area of effect as an [`NSNumber`](../../foundation/nsnumber.md).
- **`inputImage`**: A [`CIImage`](../ciimage.md) representing the input image to apply the filter to.

The following code creates a filter that adds an intense blur to the input image:

```swift
    func morphologyMaximum(inputImage: CIImage) -> CIImage? {

        let morphologyMaximumFilter = CIFilter.morphologyMaximum()
        morphologyMaximumFilter.inputImage = inputImage
        morphologyMaximumFilter.radius = 5
        return morphologyMaximumFilter.outputImage
    }
```

![Two photographs of a beach at sunset with multiple palm trees. The photo on the left is clear and crisp. In the photo on the right, a morphology maximum blur has been applied, making the image hazy and the edges of the palm trees bright and less distinct.](https://developer.apple.com/images/com.apple.coreimage/media-3544961@2x.png)

## See Also

### Filters

- [`bokehBlur()`](bokehblur().md) — Applies a bokeh effect to an image.
- [`boxBlur()`](boxblur().md) — Applies a square-shaped blur to an area of an image.
- [`discBlur()`](discblur().md) — Applies a circle-shaped blur to an area of an image.
- [`gaussianBlur()`](gaussianblur().md) — Blurs an image with a Gaussian distribution pattern.
- [`maskedVariableBlur()`](maskedvariableblur().md) — Blurs a specified portion of an image.
- [`median()`](median().md) — Calculates the median of an image to refine detail.
- [`morphologyGradient()`](morphologygradient().md) — Detects and highlights edges of objects.
- [`morphologyMinimum()`](morphologyminimum().md) — Blurs a circular area by reducing contrasting pixels.
- [`morphologyRectangleMaximum()`](morphologyrectanglemaximum().md) — Blurs a rectangular area by enlarging contrasting pixels.
- [`morphologyRectangleMinimum()`](morphologyrectangleminimum().md) — Blurs a rectangular area by reducing contrasting pixels.
- [`motionBlur()`](motionblur().md) — Creates motion blur on an image.
- [`noiseReduction()`](noisereduction().md) — Reduces noise by sharpening the edges of objects.
- [`zoomBlur()`](zoomblur().md) — Creates a zoom blur centered around a single point on the image.
