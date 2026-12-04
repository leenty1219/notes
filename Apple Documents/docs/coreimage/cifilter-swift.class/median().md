---
title: "median()"
path: /documentation/coreimage/cifilter-swift.class/median()
url: https://developer.apple.com/documentation/coreimage/cifilter-swift.class/median()
kind: method
module: Core Image
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+"
---

# median()

*Type Method*

Calculates the median of an image to refine detail.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+

```swift
class func median() -> any CIFilter & CIMedian
```

## Return Value

The blurred image.

## Discussion

This method applies the median filter to an image. The effect computes the median value of colors for a group of neighboring pixels and replaces each pixel with calculated data.

The median filter uses the following properties:

- **inputImage**: A [`CIImage`](../ciimage.md) representing the input image to apply the filter to.

The following code creates a filter that refines the detail in the input image:

```swift
    func medianBlur(inputImage: CIImage) -> CIImage? {

        let medianBlurFilter = CIFilter.median()
        medianBlurFilter.inputImage = inputImage
        return medianBlurFilter.outputImage
    }
```

![Two photographs of a beach at sunset with multiple palm trees. The photo on the left is clear. In the photo on the right, a median effect has been applied, and the image is sharper and has more detail in the leafs of the trees in the foreground.](https://developer.apple.com/images/com.apple.coreimage/media-3544967@2x.png)

## See Also

### Filters

- [`bokehBlur()`](bokehblur().md) — Applies a bokeh effect to an image.
- [`boxBlur()`](boxblur().md) — Applies a square-shaped blur to an area of an image.
- [`discBlur()`](discblur().md) — Applies a circle-shaped blur to an area of an image.
- [`gaussianBlur()`](gaussianblur().md) — Blurs an image with a Gaussian distribution pattern.
- [`maskedVariableBlur()`](maskedvariableblur().md) — Blurs a specified portion of an image.
- [`morphologyGradient()`](morphologygradient().md) — Detects and highlights edges of objects.
- [`morphologyMaximum()`](morphologymaximum().md) — Blurs a circular area by enlarging contrasting pixels.
- [`morphologyMinimum()`](morphologyminimum().md) — Blurs a circular area by reducing contrasting pixels.
- [`morphologyRectangleMaximum()`](morphologyrectanglemaximum().md) — Blurs a rectangular area by enlarging contrasting pixels.
- [`morphologyRectangleMinimum()`](morphologyrectangleminimum().md) — Blurs a rectangular area by reducing contrasting pixels.
- [`motionBlur()`](motionblur().md) — Creates motion blur on an image.
- [`noiseReduction()`](noisereduction().md) — Reduces noise by sharpening the edges of objects.
- [`zoomBlur()`](zoomblur().md) — Creates a zoom blur centered around a single point on the image.
