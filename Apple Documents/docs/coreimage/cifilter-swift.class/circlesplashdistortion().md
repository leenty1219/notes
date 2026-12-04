---
title: "circleSplashDistortion()"
path: /documentation/coreimage/cifilter-swift.class/circlesplashdistortion()
url: https://developer.apple.com/documentation/coreimage/cifilter-swift.class/circlesplashdistortion()
kind: method
module: Core Image
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+"
---

# circleSplashDistortion()

*Type Method*

Distorts an image with radiating circles to the periphery of the image.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+

```swift
class func circleSplashDistortion() -> any CIFilter & CICircleSplashDistortion
```

## Return Value

The distorted image.

## Discussion

This method applies the circle splash distortion filter to an image. This effect distorts the pixels starting at the circumference of a circle and emanating outward.

The circle splash distortion filter uses the following properties:

- **`inputImage`**: An image with the type [`CIImage`](../ciimage.md).
- **`radius`**: A `float` representing the amount in pixels the filter uses to create the distortion as an [`NSNumber`](../../foundation/nsnumber.md).
- **`center`**: A [`CGPoint`](../../corefoundation/cgpoint.md) representing the center of the image.

The following code creates a filter that results in a ripple effect applied to the image:

```swift
func circularSplash(inputImage: CIImage) -> CIImage {
    let filter = CIFilter.circleSplashDistortion()
    filter.inputImage = inputImage
    filter.center = CGPoint(x: 50.0, y: 50.0)
    filter.radius = 2.0
    return filter.outputImage!
}
```

![On the left, an image with a checkerboard pattern. On the right, the same image but with a circle splash distortion applied. The center of the image contains a checkerboard pattern with larger squares than the original. This is surrounded by stretched black and white stripes radiating out to the edge of the image.](https://developer.apple.com/images/com.apple.coreimage/media-4407306@2x.png)

## See Also

### Filters

- [`bumpDistortion()`](bumpdistortion().md) — Distorts an image with a concave or convex bump.
- [`bumpDistortionLinear()`](bumpdistortionlinear().md) — Linearly distorts an image with a concave or convex bump.
- [`circularWrap()`](circularwrap().md) — Distorts an image by increasing the distance of the center of the image.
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
