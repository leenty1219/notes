---
title: "convolution7X7()"
path: /documentation/coreimage/cifilter-swift.class/convolution7x7()
url: https://developer.apple.com/documentation/coreimage/cifilter-swift.class/convolution7x7()
kind: method
module: Core Image
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+"
---

# convolution7X7()

*Type Method*

Applies a convolution 7 x 7 filter to the `RGBA` color components of an image.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+

```swift
class func convolution7X7() -> any CIFilter & CIConvolution
```

## Return Value

The modified image.

## Discussion

This method applies the convolution 7 x 7 filter to an image. The effect uses a 7 x 7 area surrounding an input pixel, the pixel itself, and those within a distance of 3 pixels horizontally and vertically. The effect repeats this for every pixel within the image. The work area is then combined with the weight property vector to produce the processed image. This filter differs from the [`convolutionRGB7X7()`](convolutionrgb7x7().md) filter, which only processes the RGB components.

The convolution 7 x 7 filter uses the following properties:

- **`bias`**: A `float` representing the value that’s added to each output pixel as a [`NSNumber`](../../foundation/nsnumber.md).
- **`weights`**: A [`CIVector`](../civector.md) representing the convolution kernel.
- **`inputImage`**: An image with the type [`CIImage`](../ciimage.md).

> **Note**
>
>  When using a nonzero `bias` value, the output image has an infinite extent. You should crop the output image before attempting to render it.

The following code creates a filter that highlights edges in the input image:

```swift
func convolution7X7(inputImage: CIImage) -> CIImage? {
    let convolutionFilter = CIFilter.convolution7X7()
    convolutionFilter.inputImage = inputImage
    let weights: [CGFloat] = [
        0, 0, -1, -1, -1, 0, 0,
        0, -1, -3, -3, -3, -1, 0,
        -1, -3, 0, 7, 0, -3, -1,
        -1, -3, 7, 25, 7, -3, -1,
        -1, -3, 0, 7, 0, -3, -1,
        0, -1, -3, -3, -3, -1, 0,
        0, 0, -1, -1, -1, 0, 0
    ]
    let kernel = CIVector(values: weights, count: 49)
    convolutionFilter.weights = kernel
    convolutionFilter.bias = 0.0
    return convolutionFilter.outputImage!
}
```

![Two images arranged horizontally. The left image contains a photo of the Golden Gate Bridge with a clear sky as the background. The right image shows the result of applying a 7 x 7 convolution kernel that highlights edges. Fine detail and noise in the image are highlighted. ](https://developer.apple.com/images/com.apple.coreimage/media-4334871@2x.png)

## See Also

### Filters

- [`convolution3X3()`](convolution3x3().md) — Applies a convolution 3 x 3 filter to the `RGBA` components of an image.
- [`convolution5X5()`](convolution5x5().md) — Applies a convolution 5 x 5 filter to the `RGBA` components image.
- [`convolution9Horizontal()`](convolution9horizontal().md) — Applies a convolution-9 horizontal filter to the `RGBA` components of an image.
- [`convolution9Vertical()`](convolution9vertical().md) — Applies a convolution-9 vertical filter to the `RGBA` components of an image.
- [`convolutionRGB3X3()`](convolutionrgb3x3().md) — Applies a convolution 3 x 3 filter to the `RGB` components of an image.
- [`convolutionRGB5X5()`](convolutionrgb5x5().md) — Applies a convolution 5 x 5 filter to the `RGB` components of an image.
- [`convolutionRGB7X7()`](convolutionrgb7x7().md) — Applies a convolution 7 x 7 filter to the RGB components of an image.
- [`convolutionRGB9Horizontal()`](convolutionrgb9horizontal().md) — Applies a convolution 9 x 1 filter to the RGB components of an image.
- [`convolutionRGB9Vertical()`](convolutionrgb9vertical().md) — Applies a convolution 1 x 9 filter to the RGB components of an image.
