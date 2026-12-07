---
title: "glassLozenge()"
path: /documentation/coreimage/cifilter-swift.class/glasslozenge()
url: https://developer.apple.com/documentation/coreimage/cifilter-swift.class/glasslozenge()
kind: method
module: Core Image
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+"
---

# glassLozenge()

*Type Method*

Creates a lozenge-shaped lens and distorts the image.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+

```swift
class func glassLozenge() -> any CIFilter & CIGlassLozenge
```

## Return Value

The distorted image.

## Discussion

This method applies the glass lozenge filter to an image. This effect distorts an image by creating a lozenge shape placed over the input image.

The absolute threshold filter uses the following properties:

- **`inputImage`**: An image with the type [`CIImage`](../ciimage.md).
- **`radius`**: A `float` representing the radius of the lozenge distortion as an [`NSNumber`](../../foundation/nsnumber.md).
- **`refraction`**: A `float` representing the refraction of the glass as an [`NSNumber`](../../foundation/nsnumber.md).
- **`inputPoint1`**: A [`CGPoint`](../../corefoundation/cgpoint.md) representing the x and y positions that define the center of the circle at the first end of the lozenge.
- **`inputPoint2`**: A [`CGPoint`](../../corefoundation/cgpoint.md) representing the x and y positions that define the center of the circle at the second end of the lozenge.

The following code creates a filter that results in a large glass lozenge distorting the image:

```swift
func glassLozenge(inputImage: CIImage) -> CIImage {
    let filter = CIFilter.glassLozenge()
    filter.inputImage = inputImage
    filter.refraction = 1.7
    filter.point0 = CGPoint(x: 150, y: 1050)
    filter.point1 = CGPoint(x: 3050, y: 150)
    return filter.outputImage!
}
```

![Two images next to each other. The left image contains a photograph of three hydrangea flowers with leaves in the background. In the right image, the glass lozenge filter has been applied. It appears as if the glass pill shape has been placed on top of the image.](https://developer.apple.com/images/com.apple.coreimage/media-4407280@2x.png)

## See Also

### Filters

- [`bumpDistortion()`](bumpdistortion().md) — Distorts an image with a concave or convex bump.
- [`bumpDistortionLinear()`](bumpdistortionlinear().md) — Linearly distorts an image with a concave or convex bump.
- [`circleSplashDistortion()`](circlesplashdistortion().md) — Distorts an image with radiating circles to the periphery of the image.
- [`circularWrap()`](circularwrap().md) — Distorts an image by increasing the distance of the center of the image.
- [`displacementDistortion()`](displacementdistortion().md) — Applies the grayscale values of the second image to the first image.
- [`droste()`](droste().md) — Stylizes an image with the Droste effect.
- [`glassDistortion()`](glassdistortion().md) — Distorts an image by applying a glass-like texture.
- [`holeDistortion()`](holedistortion().md) — Distorts an image with a circular area that pushes the image outward.
- [`lightTunnel()`](lighttunnel().md) — Distorts an image by generating a light tunnel.
- [`ninePartStretched()`](ninepartstretched().md) — Distorts an image by stretching it between two breakpoints.
- [`ninePartTiled()`](nineparttiled().md) — Distorts an image by tiling portions of it.
- [`pinchDistortion()`](pinchdistortion().md) — Distorts an image by creating a pinch effect with stronger distortion in the center.
- [`stretchCrop()`](stretchcrop().md) — Distorts an image by stretching or cropping to fit a specified size.
- [`torusLensDistortion()`](toruslensdistortion().md) — Creates a torus-shaped lens to distort the image.
- [`twirlDistortion()`](twirldistortion().md) — Distorts an image by rotating pixels around a center point.
