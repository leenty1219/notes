---
title: "convolutionRGB5X5()"
path: /documentation/coreimage/cifilter-swift.class/convolutionrgb5x5()
url: https://developer.apple.com/documentation/coreimage/cifilter-swift.class/convolutionrgb5x5()
kind: method
module: Core Image
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# convolutionRGB5X5()

*Type Method*

Applies a convolution 5 x 5 filter to the `RGB` components of an image.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```swift
class func convolutionRGB5X5() -> any CIFilter & CIConvolution
```

## Return Value

This method applies a 5 x 5 convolution to the `RGB` components image. The effect uses a 5 x 5 area surrounding an input pixel, the pixel itself, and those within a distance of two pixels horizontally and vertically. The effect repeats this for every pixel within the image. The work area is then combined with the weight property vector to produce the processed image. This filter differs from the [`convolution5X5()`](convolution5x5().md) filter, which processes all of the color components including the alpha component.

## Discussion

The convolution-RGB 5 x 5 filter uses the following properties:

- **`inputImage`**: A [`CIImage`](../ciimage.md) containing the image to process.
- **`weights`**: A [`CIVector`](../civector.md) representing the convolution kernel.
- **`bias`**: A `float` representing the value that’s added to each output pixel.

> **Note**
>
>  When using a nonzero `bias` value, the output image has an infinite extent. You should crop the output image before attempting to render it.

The following code creates a filter that applies an unsharp kernel to the input image:

```swift
func convolutionRGB5X5(inputImage: CIImage) -> CIImage {
    let convolutionFilter = CIFilter.convolutionRGB5X5()
    convolutionFilter.inputImage = inputImage
    let blur: [CGFloat] = [
         1, 1, 1, 1, 1,
         1, 1, 1, 1, 1,
         1, 1, 1, 1, 1,
         1, 1, 1, 1, 1,
         1, 1, 1, 1, 1,
    ].map { $0/25.0 }
    let kernel = CIVector(values: blur, count: 25)
    convolutionFilter.weights = kernel
    convolutionFilter.bias = 0
    return convolutionFilter.outputImage!
}
```

![Two images arranged horizontally. The left image contains a photo of the Golden Gate Bridge with a clear sky as the background. The right image shows the result of applying a 5 x 5 box blur convolution kernel. Fine detail in the image is now blurred.](https://developer.apple.com/images/com.apple.coreimage/media-4407325@2x.png)

## See Also

### Filters

- [`convolution3X3()`](convolution3x3().md) — Applies a convolution 3 x 3 filter to the `RGBA` components of an image.
- [`convolution5X5()`](convolution5x5().md) — Applies a convolution 5 x 5 filter to the `RGBA` components image.
- [`convolution7X7()`](convolution7x7().md) — Applies a convolution 7 x 7 filter to the `RGBA` color components of an image.
- [`convolution9Horizontal()`](convolution9horizontal().md) — Applies a convolution-9 horizontal filter to the `RGBA` components of an image.
- [`convolution9Vertical()`](convolution9vertical().md) — Applies a convolution-9 vertical filter to the `RGBA` components of an image.
- [`convolutionRGB3X3()`](convolutionrgb3x3().md) — Applies a convolution 3 x 3 filter to the `RGB` components of an image.
- [`convolutionRGB7X7()`](convolutionrgb7x7().md) — Applies a convolution 7 x 7 filter to the RGB components of an image.
- [`convolutionRGB9Horizontal()`](convolutionrgb9horizontal().md) — Applies a convolution 9 x 1 filter to the RGB components of an image.
- [`convolutionRGB9Vertical()`](convolutionrgb9vertical().md) — Applies a convolution 1 x 9 filter to the RGB components of an image.
