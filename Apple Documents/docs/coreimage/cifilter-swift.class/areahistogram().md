---
title: "areaHistogram()"
path: /documentation/coreimage/cifilter-swift.class/areahistogram()
url: https://developer.apple.com/documentation/coreimage/cifilter-swift.class/areahistogram()
kind: method
module: Core Image
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+"
---

# areaHistogram()

*Type Method*

Returns a histogram of a specified area of the image.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+

```swift
class func areaHistogram() -> any CIFilter & CIAreaHistogram
```

## Return Value

A 1 pixel high image containing the calculated histogram`.`

## Discussion

This filter calculates histograms of the red, green, blue, and alpha colors in the region defined by `extent`. The `count` property controls the number of bins (or width) of the histogram. The filter scales the histogram so that the total of all the counts in the bins equals `scale`.

The area histogram filter uses the following properties:

- **`inputImage`**: An image with the type [`CIImage`](../ciimage.md).
- **`extent`**: A [`CGRect`](../../corefoundation/cgrect.md) that specifies the subregion of the image that you want to process.
- **`scale`**: The scale value to use for the histogram values. If the scale is 1, then the total of all the counts in the histogram equals 1.
- **`count`**: The number of bins for the histogram. This value determines the width of the output image. Minimum value 1, maximum value 2048.

The following code creates a filter that results in an image that has a height of 1 pixel and a width of 256 pixels. The pixel color components contain the histogram values.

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
```

To display the histogram, you can use the [`histogramDisplay()`](histogramdisplay().md) filter:

```swift
func histogramDisplay(inputImage: CIImage) -> CIImage {
    let filter = CIFilter.histogramDisplay()
    filter.inputImage = areaHistogram(inputImage: inputImage)
    filter.highLimit = 1
    filter.height = 100
    filter.lowLimit = 0
    return filter.outputImage!
}

```

![Two images arranged horizontally. The left image contains a photograph of three hydrangea flowers with leaves in the background. The image on the right shows the result of the histogram display filter. There are three overlaid charts showing the histogram of the red, green, and blue components.](https://developer.apple.com/images/com.apple.coreimage/media-4332392@2x.png)

## See Also

### Filters

- [`areaAverage()`](areaaverage().md) — Returns a 1 x 1 pixel image that contains the average color for the region of interest.
- [`areaLogarithmicHistogram()`](arealogarithmichistogram().md) — Returns a logarithmic histogram of a specified area of the image.
- [`areaMaximum()`](areamaximum().md) — Calculates the maximum color components of a specified area of the image.
- [`areaMaximumAlpha()`](areamaximumalpha().md) — Finds the pixel with the highest alpha value.
- [`areaMinimum()`](areaminimum().md) — Calculates the minimum color component values for a specified area of the image.
- [`areaMinimumAlpha()`](areaminimumalpha().md) — Calculates the pixel within a specified area that has the smallest alpha value.
- [`areaMinMax()`](areaminmax().md) — Calculates minimum and maximum color components for a specified area of the image.
- [`areaMinMaxRed()`](areaminmaxred().md) — Calculates the minimum and maximum red component value.
- [`columnAverage()`](columnaverage().md) — Calculates the average color for a specified column of an image.
- [`histogramDisplay()`](histogramdisplay().md) — Generates a histogram map from the image.
- [`kMeans()`](kmeans().md) — Applies the k-means algorithm to find the most common colors in an image.
- [`rowAverage()`](rowaverage().md) — Calculates the average color for the specified row of pixels in an image.
