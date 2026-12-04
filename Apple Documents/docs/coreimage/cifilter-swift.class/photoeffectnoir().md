---
title: "photoEffectNoir()"
path: /documentation/coreimage/cifilter-swift.class/photoeffectnoir()
url: https://developer.apple.com/documentation/coreimage/cifilter-swift.class/photoeffectnoir()
kind: method
module: Core Image
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+"
---

# photoEffectNoir()

*Type Method*

Adjusts an image’s colors to black and white and intensifies the contrast.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+

```swift
class func photoEffectNoir() -> any CIFilter & CIPhotoEffect
```

## Return Value

The modified image.

## Discussion

This method applies a preconfigured set of effects that imitate black-and-white photography film and intensifies the contrast.

The photo effect noir filter uses the following property:

- **`inputImage`**: An image with the type [`CIImage`](../ciimage.md).

The following code creates a filter that results in a black-and-white image:

```swift
func photoEffectNoir(inputImage: CIImage ) -> CIImage {
    let photoEffect = CIFilter.photoEffectNoir()
    photoEffect.inputImage = inputImage
    return photoEffect.outputImage!
}
```

![Two pictures of a pink flower surrounded by foliage. The photo on the left shows a single flower photographed close-up, in focus, with good light and no effects. In the photo on the right, a photo effect noir filter is applied, transforming the colors in the image to grayscale with darker contrast.](https://developer.apple.com/images/com.apple.coreimage/media-3545032@2x.png)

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
