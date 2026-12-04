---
title: "areaMinimumAlpha()"
path: /documentation/coreimage/cifilter-swift.class/areaminimumalpha()
url: https://developer.apple.com/documentation/coreimage/cifilter-swift.class/areaminimumalpha()
kind: method
module: Core Image
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+"
---

# areaMinimumAlpha()

*Type Method*

Calculates the pixel within a specified area that has the smallest alpha value.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+

```swift
class func areaMinimumAlpha() -> any CIFilter & CIAreaMinimumAlpha
```

## Return Value

A 1 x 1 pixel image containing the color with the smallest alpha value.

## Discussion

This method applies the area minimum alpha filter to an image. This effect finds and returns the pixel with the lowest alpha value in the region defined by `extent`.

The area minimum alpha filter uses the following properties:

- **`inputImage`**: An image with the type [`CIImage`](../ciimage.md).
- **`extent`**: A [`CGRect`](../../corefoundation/cgrect.md) that specifies the subregion of the image that you want to process.

The following code creates a filter that results in a 1 x 1 pixel image containing the color with the lowest alpha value:

```swift
func areaMinimumAlpha(inputImage: CIImage) -> CIImage {
    let filter = CIFilter.areaMinimumAlpha()
    filter.inputImage = inputImage
    filter.extent = CGRect(
        x: inputImage.extent.width/2-250,
        y: inputImage.extent.height/2-250,
        width: 500,
        height: 500)
     return filter.outputImage!
}
```

![Two images side by side arranged horizontally. The left image is a photograph of a modern brick building. An outlined square highlights a 500 x 500 pixel region in the image. The right image contains the result of running the area minimum alpha filter. It contains the color from the highlighted square that has the minimum alpha value.](https://developer.apple.com/images/com.apple.coreimage/media-4332169@2x.png)

## See Also

### Filters

- [`areaAverage()`](areaaverage().md) — Returns a 1 x 1 pixel image that contains the average color for the region of interest.
- [`areaHistogram()`](areahistogram().md) — Returns a histogram of a specified area of the image.
- [`areaLogarithmicHistogram()`](arealogarithmichistogram().md) — Returns a logarithmic histogram of a specified area of the image.
- [`areaMaximum()`](areamaximum().md) — Calculates the maximum color components of a specified area of the image.
- [`areaMaximumAlpha()`](areamaximumalpha().md) — Finds the pixel with the highest alpha value.
- [`areaMinimum()`](areaminimum().md) — Calculates the minimum color component values for a specified area of the image.
- [`areaMinMax()`](areaminmax().md) — Calculates minimum and maximum color components for a specified area of the image.
- [`areaMinMaxRed()`](areaminmaxred().md) — Calculates the minimum and maximum red component value.
- [`columnAverage()`](columnaverage().md) — Calculates the average color for a specified column of an image.
- [`histogramDisplay()`](histogramdisplay().md) — Generates a histogram map from the image.
- [`kMeans()`](kmeans().md) — Applies the k-means algorithm to find the most common colors in an image.
- [`rowAverage()`](rowaverage().md) — Calculates the average color for the specified row of pixels in an image.
