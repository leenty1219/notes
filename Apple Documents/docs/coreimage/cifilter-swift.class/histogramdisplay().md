---
title: "histogramDisplay()"
path: /documentation/coreimage/cifilter-swift.class/histogramdisplay()
url: https://developer.apple.com/documentation/coreimage/cifilter-swift.class/histogramdisplay()
kind: method
module: Core Image
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+"
---

# histogramDisplay()

*Type Method*

Generates a histogram map from the image.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+

```swift
class func histogramDisplay() -> any CIFilter & CIHistogramDisplay
```

## Return Value

The generated image.

## Discussion

This method applies the histogram display filter to the result of the output from the [`areaHistogram()`](areahistogram().md) filter. This effect shows a graphical representation of the tonal distribution of colors in the image.

The histogram display filter uses the following properties:

- **`inputImage`**: An image with the type [`CIImage`](../ciimage.md). Typically this is the output from the area histogram filter.
- **`height`**: A `float` representing the height of the generated histogram image as an [`NSNumber`](../../foundation/nsnumber.md).
- **`lowLimit`**: A `float` representing the fraction of the left portion of the histogram image to make darker as an [`NSNumber`](../../foundation/nsnumber.md).
- **`hightLimit`**: A `float` representing the fraction of the right portion of the histogram to make lighter as an [`NSNumber`](../../foundation/nsnumber.md).

The following code creates a filter that results in a histogram diagram generated from the input image:

```swift
func areaHistogram(inputImage: CIImage) -> CIImage {
    let filter = CIFilter.areaHistogram()
    filter.inputImage = inputImage
    filter.count = 256
    filter.scale = 50
    filter.extent = CGRect(
        x: inputImage.extent.width/2-250,
        y: inputImage.extent.height/2-250,
        width: 500,
        height: 500)
    return filter.outputImage!
}

func histogramDisplay(inputImage: CIImage) -> CIImage {
    let filter = CIFilter.histogramDisplay()
    filter.inputImage = areaHistogram(inputImage: inputImage)
    filter.highLimit = 1
    filter.height = 100
    filter.lowLimit = 0
    return filter.outputImage!
}
```

![Two images side by side horizontally. The left image is a modern building with white concrete and tinted glass windows with a clear sky in the background. The right image is the result of applying the histogram display filter to the output of the area histogram filter. There are three overlaid charts representing the histograms for the red, green, and blue components.](https://developer.apple.com/images/com.apple.coreimage/media-4332168@2x.png)

## See Also

### Filters

- [`areaAverage()`](areaaverage().md) — Returns a 1 x 1 pixel image that contains the average color for the region of interest.
- [`areaHistogram()`](areahistogram().md) — Returns a histogram of a specified area of the image.
- [`areaLogarithmicHistogram()`](arealogarithmichistogram().md) — Returns a logarithmic histogram of a specified area of the image.
- [`areaMaximum()`](areamaximum().md) — Calculates the maximum color components of a specified area of the image.
- [`areaMaximumAlpha()`](areamaximumalpha().md) — Finds the pixel with the highest alpha value.
- [`areaMinimum()`](areaminimum().md) — Calculates the minimum color component values for a specified area of the image.
- [`areaMinimumAlpha()`](areaminimumalpha().md) — Calculates the pixel within a specified area that has the smallest alpha value.
- [`areaMinMax()`](areaminmax().md) — Calculates minimum and maximum color components for a specified area of the image.
- [`areaMinMaxRed()`](areaminmaxred().md) — Calculates the minimum and maximum red component value.
- [`columnAverage()`](columnaverage().md) — Calculates the average color for a specified column of an image.
- [`kMeans()`](kmeans().md) — Applies the k-means algorithm to find the most common colors in an image.
- [`rowAverage()`](rowaverage().md) — Calculates the average color for the specified row of pixels in an image.
