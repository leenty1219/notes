---
title: "vignetteEffect()"
path: /documentation/coreimage/cifilter-swift.class/vignetteeffect()
url: https://developer.apple.com/documentation/coreimage/cifilter-swift.class/vignetteeffect()
kind: method
module: Core Image
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+"
---

# vignetteEffect()

*Type Method*

Gradually darkens a specified area of an image.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+

```swift
class func vignetteEffect() -> any CIFilter & CIVignetteEffect
```

## Return Value

The modified image.

## Discussion

This method applies the vignette effect filter to an image. This effect reduces brightness of the image at the periphery of a specified region.

The vignette effect filter uses the following properties:

- **`inputImage`**: An image with the type [`CIImage`](../ciimage.md).
- **`intensity`**: A `float` representing the intensity of the vignette effect as an [`NSNumber`](../../foundation/nsnumber.md).
- **`radius`**: A `float` representing the radius of the effect as an [`NSNumber`](../../foundation/nsnumber.md).
- **`falloff`**: A `float` representing the fall off of brightness toward the edge of the image as an [`NSNumber`](../../foundation/nsnumber.md).
- **`center`**: A [`CGPoint`](../../corefoundation/cgpoint.md) representing the center of the image.

The following code creates a filter that darkens the edges of an area on the input image:

```swift
func vignetteEffect(inputImage: CIImage ) -> CIImage {
    let vignetteFilter = CIFilter.vignetteEffect()
    vignetteFilter.inputImage = inputImage
    vignetteFilter.intensity = 1
    vignetteFilter.radius = 650
    vignetteFilter.falloff = 0.5
    vignetteFilter.center = CGPoint(x: 1024, y: 768)
    return vignetteFilter.outputImage!
}
```

![Two pictures of a pink flower surrounded by foliage. The photo on the left shows a single flower photographed close-up, in focus, with good light and no effects. In the photo on the right, a vignette effect filter is applied, resulting in a gradual reduction of an image brightness and reduction of saturation in the periphery. ](https://developer.apple.com/images/com.apple.coreimage/media-3600013@2x.png)

## See Also

### Color Effect Filters

- [`colorCrossPolynomial()`](colorcrosspolynomial().md) — Adjusts an image’s color by applying polynomial cross-products.
- [`colorCube()`](colorcube().md) — Adjusts an image’s pixels using a three-dimensional color table.
- [`colorCubeWithColorSpace()`](colorcubewithcolorspace().md) — Adjusts an image’s pixels using a three-dimensional color table in specified color space.
- [`colorCubesMixedWithMask()`](colorcubesmixedwithmask().md) — Alters an image’s pixels using a three-dimensional color tables and a mask image.
- [`colorCurves()`](colorcurves().md) — Adjusts an image’s color curves.
- [`colorInvert()`](colorinvert().md) — Inverts an image’s colors.
- [`colorMap()`](colormap().md) — Performs a transformation of the input image colors to colors from a gradient image.
- [`colorMonochrome()`](colormonochrome().md) — Adjusts an image’s colors to shades of a single color.
- [`colorPosterize()`](colorposterize().md) — Flattens an image’s colors.
- [`convertLabToRGB()`](convertlabtorgb().md) — Converts an image from CIELAB to RGB color space.
- [`convertRGBtoLab()`](convertrgbtolab().md) — Converts an image from RGB to CIELAB color space.
- [`dither()`](dither().md) — Applies randomized noise to produce a processed look.
- [`documentEnhancer()`](documentenhancer().md) — Adjusts an image’s shadows and contrast.
- [`falseColor()`](falsecolor().md) — Replaces an image’s colors with specified colors.
- [`labDeltaE()`](labdeltae().md) — Compares an image’s color values.
