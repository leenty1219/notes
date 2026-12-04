---
title: "droste()"
path: /documentation/coreimage/cifilter-swift.class/droste()
url: https://developer.apple.com/documentation/coreimage/cifilter-swift.class/droste()
kind: method
module: Core Image
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+"
---

# droste()

*Type Method*

Stylizes an image with the Droste effect.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+

```swift
class func droste() -> any CIFilter & CIDroste
```

## Return Value

The distorted image.

## Discussion

This method applies the Droste filter to an image. This effect creates a Droste effect that distorts the image by repeating smaller versions of the same image within itself.

The Droste filter uses the following properties:

- **`inputImage`**: An image with the type [`CIImage`](../ciimage.md).
- **`rotation`**: A `float` representing the angle of the rotation, in radians, as an [`NSNumber`](../../foundation/nsnumber.md).
- **`zoom`**: A `float` representing the zoom of the effect as an [`NSNumber`](../../foundation/nsnumber.md).
- **`periodicity`**: A float representing the amount of intervals as an [`NSNumber`](../../foundation/nsnumber.md).
- **`inputInsetPoint1`**: A [`CGPoint`](../../corefoundation/cgpoint.md) representing the x and y position that defines the first inset point.
- **`inputInsetPoint0`**: A [`CGPoint`](../../corefoundation/cgpoint.md) representing the x and y position that defines the second inset point.
- **`inputStrands`**: A float representing the amount of strands as an [`NSNumber`](../../foundation/nsnumber.md).

The following code creates a filter that results in the image becoming a repeated, scaled pattern:

```swift
func drosteFilter(inputImage: CIImage) -> CIImage {
    let filter = CIFilter.droste()
    filter.inputImage = inputImage
    filter.insetPoint1 = CGPoint(
        x: inputImage.extent.size.width * 0.2,
        y: inputImage.extent.size.height * 0.2
    )
    filter.insetPoint0 = CGPoint(
        x: inputImage.extent.size.width * 0.8,
        y: inputImage.extent.size.height * 0.8
    )
    filter.periodicity = 1
    filter.rotation = 0
    filter.strands = 1
    filter.zoom = 1
    return filter.outputImage!.cropped(to: inputImage.extent)
}
```

![Two images arranged horizontally. The left image contains a photograph of a vineyard with a partially cloudy sky. The right image shows the result of applying a Droste filter. A portion of the image has been rotated and then repeatedly scaled.](https://developer.apple.com/images/com.apple.coreimage/media-4407275@2x.png)

## See Also

### Filters

- [`bumpDistortion()`](bumpdistortion().md) — Distorts an image with a concave or convex bump.
- [`bumpDistortionLinear()`](bumpdistortionlinear().md) — Linearly distorts an image with a concave or convex bump.
- [`circleSplashDistortion()`](circlesplashdistortion().md) — Distorts an image with radiating circles to the periphery of the image.
- [`circularWrap()`](circularwrap().md) — Distorts an image by increasing the distance of the center of the image.
- [`displacementDistortion()`](displacementdistortion().md) — Applies the grayscale values of the second image to the first image.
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
