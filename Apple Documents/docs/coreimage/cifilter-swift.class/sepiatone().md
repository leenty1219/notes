---
title: "sepiaTone()"
path: /documentation/coreimage/cifilter-swift.class/sepiatone()
url: https://developer.apple.com/documentation/coreimage/cifilter-swift.class/sepiatone()
kind: method
module: Core Image
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+"
---

# sepiaTone()

*Type Method*

Adjusts an image’s colors to shades of brown.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+

```swift
class func sepiaTone() -> any CIFilter & CISepiaTone
```

## Return Value

The modified image.

## Mentioned in

- [Simulating Scratchy Analog Film](../simulating-scratchy-analog-film.md)
- [Processing an Image Using Built-in Filters](../processing-an-image-using-built-in-filters.md)

## Discussion

This method applies the sepia tone filter to an image. The effect maps the colors of the `inputImage` to various shades of brown.

The sepia tone filter uses the following property:

- **`inputImage`**: An image with the type [`CIImage`](../ciimage.md).

The following code creates a filter that results in the input image transforming to a brown hue:

```swift
func sepiaTone(inputImage: CIImage ) -> CIImage {
    let sepiaToneFilter = CIFilter.sepiaTone()
    sepiaToneFilter.inputImage = inputImage
    sepiaToneFilter.intensity = 1
    return sepiaToneFilter.outputImage!
}
```

![Two pictures of a pink flower surrounded by foliage. The photo on the left shows a single flower photographed close-up, in focus, with good light and no effects. In the photo on the right, a photo effect sepia tone filter is applied, transforming the colors in the image to a brown hue. ](https://developer.apple.com/images/com.apple.coreimage/media-3545028@2x.png)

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
