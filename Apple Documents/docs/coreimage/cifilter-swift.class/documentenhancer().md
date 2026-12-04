---
title: "documentEnhancer()"
path: /documentation/coreimage/cifilter-swift.class/documentenhancer()
url: https://developer.apple.com/documentation/coreimage/cifilter-swift.class/documentenhancer()
kind: method
module: Core Image
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+"
---

# documentEnhancer()

*Type Method*

Adjusts an image’s shadows and contrast.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+

```swift
class func documentEnhancer() -> any CIFilter & CIDocumentEnhancer
```

## Return Value

The modified image.

## Discussion

This method applies the document enhancer filter to an image. The effect removes unwanted shadows while whitening the background and enhancing contrast. The filter is commonly used to enhance scanned documents.

The document enhancer filter uses the following properties:

- **`inputImage`**: An image with the type [`CIImage`](../ciimage.md).
- **`amount`**: A `float` representing the desired strength of the effect as an [`NSNumber`](../../foundation/nsnumber.md).

The following code creates a filter that adds brightness to the input image:

```swift
func documentEnhancer(inputImage: CIImage) -> CIImage {
    let documentEnhancerFilter = CIFilter.documentEnhancer()
    documentEnhancerFilter.inputImage = inputImage
    documentEnhancerFilter.amount = 4
    return documentEnhancerFilter.outputImage!
}
```

![Two pictures of a pink flower surrounded by foliage. The photo on the left shows a single flower photographed close-up, in focus, with good light and no effects. In the photo on the right, a document enhancer filter is applied, resulting in a brighter image with less saturation.](https://developer.apple.com/images/com.apple.coreimage/media-3545030@2x.png)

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
- [`falseColor()`](falsecolor().md) — Replaces an image’s colors with specified colors.
- [`labDeltaE()`](labdeltae().md) — Compares an image’s color values.
- [`maskToAlpha()`](masktoalpha().md) — Converts an image to a white image with an alpha component.
