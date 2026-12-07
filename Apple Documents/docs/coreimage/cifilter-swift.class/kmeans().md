---
title: "kMeans()"
path: /documentation/coreimage/cifilter-swift.class/kmeans()
url: https://developer.apple.com/documentation/coreimage/cifilter-swift.class/kmeans()
kind: method
module: Core Image
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+"
---

# kMeans()

*Type Method*

Applies the k-means algorithm to find the most common colors in an image.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+

```swift
class func kMeans() -> any CIFilter & CIKMeans
```

## Return Value

A one-dimensional [`CIImage`](../ciimage.md) containing the colors.

## Discussion

This filter uses the k-means clustering algorithm to find the most common colors in an input image. The result is a [`CIImage`](../ciimage.md) with `count` x 1 dimensions. Each `RGBA` pixel in the result image represents the center of a k-means cluster. The `RGB` components contain the color and the alpha component represents the weight of the color. You typically use the [`kMeans()`](kmeans().md) filter in conjunction with the [`palettize()`](palettize().md) filter to produce an image with a reduced number of colors.

- **`inputImage`**: A [`CIImage`](../ciimage.md) to process.
- **`extent`**: A [`CGRect`](../../corefoundation/cgrect.md) specifying the area of the image to analyze.
- **`means`**: An optional [`CIImage`](../ciimage.md) containing a set of colors to use as seeds for the k-means clustering.
- **`count`**: The number of k-means color clusters that should be created. Maximum is `128`, and default is `8`.
- **`passes`**: The number of k-means passes that should run. Maximum is `20`, and default is `5`.
- **`perceptual`**: Whether the k-means color palette should use a perceptual color space.

> **Tip**
>
>  The colors in the result of the [`kMeans()`](kmeans().md) filter have an alpha component that indicates the weight of the color. You should set this value one using [`settingAlphaOne(in:)`](../ciimage/settingalphaone(in_)~ce3b95.md) before using the palette.

The following code example uses the [`kMeans()`](kmeans().md) filter followed by the [`palettize()`](palettize().md) filter to reduce the colors in the image to four:

```swift
func kMeans(inputImage: CIImage) -> CIImage {
    let filter = CIFilter.kMeans()
    filter.inputImage = inputImage
    filter.extent = inputImage.extent
    filter.count = 4
    filter.passes = 5
    return filter.outputImage!
}

func palettize(inputImage: CIImage, paletteImage: CIImage) -> CIImage {
    let palettize = CIFilter.palettize()
    palettize.inputImage = inputImage
    palettize.paletteImage = paletteImage
    return palettize.outputImage!
}

let palette = kMeans(inputImage: image)
let palettized = palettize(inputImage: image, palette.settingAlphaOne(in: palette.extent))
```

![Three images arranged horizontally. The image on the left is a closeup photograph of a cactus. The center image consists of squares arranged vertically showing the four main colors from the left image. The image on the right shows the image with the reduced colors.](https://developer.apple.com/images/com.apple.coreimage/media-4332587@2x.png)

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
- [`histogramDisplay()`](histogramdisplay().md) — Generates a histogram map from the image.
- [`rowAverage()`](rowaverage().md) — Calculates the average color for the specified row of pixels in an image.
