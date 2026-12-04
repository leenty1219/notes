---
title: "colorMonochrome()"
path: /documentation/coreimage/cifilter-swift.class/colormonochrome()
url: https://developer.apple.com/documentation/coreimage/cifilter-swift.class/colormonochrome()
kind: method
module: Core Image
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+"
---

# colorMonochrome()

*Type Method*

Adjusts an image’s colors to shades of a single color.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+

```swift
class func colorMonochrome() -> any CIFilter & CIColorMonochrome
```

## Return Value

The modified image.

## Discussion

This method applies the color monochrome filter to an image. The effect remaps the colors of the image to shades of the specified color.

The color monochrome filter uses the following properties:

- **`inputImage`**: An image with the type [`CIImage`](../ciimage.md).
- **`color`**: The color to map the input image colors to, as a [`CIColor`](../cicolor.md).
- **`intensity`**: A `float` representing the desired strength of the effect as an [`NSNumber`](../../foundation/nsnumber.md).

The following code creates a filter that results in the colors of the image becoming shades of red:

```swift
func colorMonochrome(inputImage: CIImage) -> CIImage {
    let colorMonochromeFilter = CIFilter.colorMonochrome()
    colorMonochromeFilter.inputImage = inputImage
    colorMonochromeFilter.color = CIColor(red: 1, green: 0, blue: 0)
    colorMonochromeFilter.intensity = 1
    return colorMonochromeFilter.outputImage!
}
```

![Two pictures of a pink flower surrounded by foliage. The photo on the left shows a single flower photographed close-up, in focus, with good light and no effects. In the photo on the right, a color monochrome filter is applied, transforming the colors in the image to a red hue.](https://developer.apple.com/images/com.apple.coreimage/media-3545012@2x.png)

## See Also

### Color Effect Filters

- [`colorCrossPolynomial()`](colorcrosspolynomial().md) — Adjusts an image’s color by applying polynomial cross-products.
- [`colorCube()`](colorcube().md) — Adjusts an image’s pixels using a three-dimensional color table.
- [`colorCubeWithColorSpace()`](colorcubewithcolorspace().md) — Adjusts an image’s pixels using a three-dimensional color table in specified color space.
- [`colorCubesMixedWithMask()`](colorcubesmixedwithmask().md) — Alters an image’s pixels using a three-dimensional color tables and a mask image.
- [`colorCurves()`](colorcurves().md) — Adjusts an image’s color curves.
- [`colorInvert()`](colorinvert().md) — Inverts an image’s colors.
- [`colorMap()`](colormap().md) — Performs a transformation of the input image colors to colors from a gradient image.
- [`colorPosterize()`](colorposterize().md) — Flattens an image’s colors.
- [`convertLabToRGB()`](convertlabtorgb().md) — Converts an image from CIELAB to RGB color space.
- [`convertRGBtoLab()`](convertrgbtolab().md) — Converts an image from RGB to CIELAB color space.
- [`dither()`](dither().md) — Applies randomized noise to produce a processed look.
- [`documentEnhancer()`](documentenhancer().md) — Adjusts an image’s shadows and contrast.
- [`falseColor()`](falsecolor().md) — Replaces an image’s colors with specified colors.
- [`labDeltaE()`](labdeltae().md) — Compares an image’s color values.
- [`maskToAlpha()`](masktoalpha().md) — Converts an image to a white image with an alpha component.
