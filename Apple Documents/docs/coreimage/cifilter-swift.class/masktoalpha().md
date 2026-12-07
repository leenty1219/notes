---
title: "maskToAlpha()"
path: /documentation/coreimage/cifilter-swift.class/masktoalpha()
url: https://developer.apple.com/documentation/coreimage/cifilter-swift.class/masktoalpha()
kind: method
module: Core Image
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+"
---

# maskToAlpha()

*Type Method*

Converts an image to a white image with an alpha component.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+

```swift
class func maskToAlpha() -> any CIFilter & CIMaskToAlpha
```

## Return Value

The modified image.

## Discussion

This method applies the mask-to-alpha filter to an image. The value of the alpha component is determined by the grayscale value of the input image. Black pixels become completely transparent, white pixels are completely solid.

The mask-to-alpha filter uses the following properties:

- **`inputImage`**: An image with the type [`CIImage`](../ciimage.md).

The following code creates a filter that makes the input image’s background transparent:

```swift
func maskToAlpha(inputImage: CIImage) -> CIImage {
    let maskToAlphaFilter = CIFilter.maskToAlpha()
    maskToAlphaFilter.inputImage = inputImage
    return maskToAlphaFilter.outputImage!
}
```

![Two photographs of a triangle, hexagon, circle, and a square arranged in the center of the image on a black background. In the photo on the right, a mask-to-alpha filter is applied. The image no longer has a black background and all of the white shapes are now on a transparent layer.](https://developer.apple.com/images/com.apple.coreimage/media-3545058@2x.png)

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
