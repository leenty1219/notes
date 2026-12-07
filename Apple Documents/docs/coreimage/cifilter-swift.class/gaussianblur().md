---
title: "gaussianBlur()"
path: /documentation/coreimage/cifilter-swift.class/gaussianblur()
url: https://developer.apple.com/documentation/coreimage/cifilter-swift.class/gaussianblur()
kind: method
module: Core Image
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+"
---

# gaussianBlur()

*Type Method*

Blurs an image with a Gaussian distribution pattern.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+

```swift
class func gaussianBlur() -> any CIFilter & CIGaussianBlur
```

## Return Value

The blurred image.

## Discussion

This method applies a Gaussian blur filter to an image. The effect targets the pixels within a circle defined by a `radius` and uses Gaussian ditribution to blur the image from the center out.

The Gaussian blur filter uses the following properties:

- **`radius`**: A `float` representing the area of effect as an [`NSNumber`](../../foundation/nsnumber.md).
- **`inputImage`**: A [`CIImage`](../ciimage.md) representing the input image to apply the filter to.

The following code creates a filter that adds a heavy blur to the input image:

```swift
    func gaussianBlur(inputImage: CIImage) -> CIImage? {

        let gaussianBlurFilter = CIFilter.gaussianBlur()
        gaussianBlurFilter.inputImage = inputImage
        gaussianBlurFilter.radius = 10
        return gaussianBlurFilter.outputImage
    }
```

![Two photographs of a beach at sunset with multiple palm trees. A Gaussian blur filter has been applied to the photo on the right. It is smaller than the one on the left, and has an intense blur effect that makes the entire image very hazy.](https://developer.apple.com/images/com.apple.coreimage/media-3544963@2x.png)

## See Also

### Filters

- [`bokehBlur()`](bokehblur().md) — Applies a bokeh effect to an image.
- [`boxBlur()`](boxblur().md) — Applies a square-shaped blur to an area of an image.
- [`discBlur()`](discblur().md) — Applies a circle-shaped blur to an area of an image.
- [`maskedVariableBlur()`](maskedvariableblur().md) — Blurs a specified portion of an image.
- [`median()`](median().md) — Calculates the median of an image to refine detail.
- [`morphologyGradient()`](morphologygradient().md) — Detects and highlights edges of objects.
- [`morphologyMaximum()`](morphologymaximum().md) — Blurs a circular area by enlarging contrasting pixels.
- [`morphologyMinimum()`](morphologyminimum().md) — Blurs a circular area by reducing contrasting pixels.
- [`morphologyRectangleMaximum()`](morphologyrectanglemaximum().md) — Blurs a rectangular area by enlarging contrasting pixels.
- [`morphologyRectangleMinimum()`](morphologyrectangleminimum().md) — Blurs a rectangular area by reducing contrasting pixels.
- [`motionBlur()`](motionblur().md) — Creates motion blur on an image.
- [`noiseReduction()`](noisereduction().md) — Reduces noise by sharpening the edges of objects.
- [`zoomBlur()`](zoomblur().md) — Creates a zoom blur centered around a single point on the image.
