---
title: "circularWrap()"
path: /documentation/coreimage/cifilter-swift.class/circularwrap()
url: https://developer.apple.com/documentation/coreimage/cifilter-swift.class/circularwrap()
kind: method
module: Core Image
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+"
---

# circularWrap()

*Type Method*

Distorts an image by increasing the distance of the center of the image.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+

```swift
class func circularWrap() -> any CIFilter & CICircularWrap
```

## Return Value

The distorted image.

## Discussion

This method applies the circular wrap filter to an image. This effect wraps an image around a transparent circle. The distortion of the image increases with the distance from the center of the circle.

The circular wrap filter uses the following properties:

- **`inputImage`**: An image with the type [`CIImage`](../ciimage.md).
- **`angle`**: A `float` representing the angle of the wrap, in radians, as an [`NSNumber`](../../foundation/nsnumber.md).
- **`radius`**: A `float` representing the amount of pixels the filter uses to create the distortion as an [`NSNumber`](../../foundation/nsnumber.md).
- **`center`**: A set of coordinates marking the center of the image as a [`CGPoint`](../../corefoundation/cgpoint.md).

The following code creates a filter that results in a circular image generated from the input image:

```swift
func circularWrap(inputImage: CIImage) -> CIImage {    let filter = CIFilter.circularWrap()
    filter.inputImage = inputImage
    filter.center = CGPoint(
        x: inputImage.extent.size.width/2,
        y: inputImage.extent.size.height/2
    )
    filter.angle = .pi
    filter.radius = 90
    return filter.outputImage!
}

let text = CIFilter.textImageGenerator()
text.text = "Core Image"
text.fontSize = 100
text.fontName = "Chalkboard"
text.outputImage!
circularWrap(inputImage: text.outputImage!)
```

![On the left, an image with the text “Core Image”. On the right, the same image with the text wrapped around a circle.](https://developer.apple.com/images/com.apple.coreimage/media-4407319@2x.png)

## See Also

### Filters

- [`bumpDistortion()`](bumpdistortion().md) — Distorts an image with a concave or convex bump.
- [`bumpDistortionLinear()`](bumpdistortionlinear().md) — Linearly distorts an image with a concave or convex bump.
- [`circleSplashDistortion()`](circlesplashdistortion().md) — Distorts an image with radiating circles to the periphery of the image.
- [`displacementDistortion()`](displacementdistortion().md) — Applies the grayscale values of the second image to the first image.
- [`droste()`](droste().md) — Stylizes an image with the Droste effect.
- [`glassDistortion()`](glassdistortion().md) — Distorts an image by applying a glass-like texture.
- [`glassLozenge()`](glasslozenge().md) — Creates a lozenge-shaped lens and distorts the image.
- [`holeDistortion()`](holedistortion().md) — Distorts an image with a circular area that pushes the image outward.
- [`lightTunnel()`](lighttunnel().md) — Distorts an image by generating a light tunnel.
- [`ninePartStretched()`](ninepartstretched().md) — Distorts an image by stretching it between two breakpoints.
- [`ninePartTiled()`](nineparttiled().md) — Distorts an image by tiling portions of it.
- [`pinchDistortion()`](pinchdistortion().md) — Distorts an image by creating a pinch effect with stronger distortion in the center.
- [`stretchCrop()`](stretchcrop().md) — Distorts an image by stretching or cropping to fit a specified size.
- [`torusLensDistortion()`](toruslensdistortion().md) — Creates a torus-shaped lens to distort the image.
- [`twirlDistortion()`](twirldistortion().md) — Distorts an image by rotating pixels around a center point.
