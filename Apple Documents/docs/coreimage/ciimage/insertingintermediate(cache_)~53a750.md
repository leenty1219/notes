---
title: "insertingIntermediate(cache:)"
path: /documentation/coreimage/ciimage/insertingintermediate(cache:)
url: https://developer.apple.com/documentation/coreimage/ciimage/insertingintermediate(cache:)
kind: method
module: Core Image
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+"
---

# insertingIntermediate(cache:)

*Instance Method*

Create an image that inserts a intermediate that is cacheable.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+

```swift
func insertingIntermediate(cache: Bool) -> CIImage
```

## Parameters

- `cache`: Controls if Core Image caches the returned image. If `true`, this intermediate will be cacheable even if [`cacheIntermediates`](../cicontextoption/cacheintermediates.md) is false. If `false`, the intermediate will be not be cached if [`cacheIntermediates`](../cicontextoption/cacheintermediates.md) is false.

## Return Value

An autoreleased [`CIImage`](../ciimage.md).

## See Also

### Creating an Image by Modifying an Existing Image

- [`applyingFilter(_:parameters:)`](applyingfilter(__parameters_)~9a6447.md) — Returns a new image created by applying a filter to the original image with the specified name and parameters.
- [`applyingFilter(_:)`](applyingfilter(__)~1d432a.md) — Applies the filter to an image and returns the output.
- [`transformed(by:)`](transformed(by_)~579fe2.md) — Returns a new image that represents the original image after applying an affine transform.
- [`transformed(by:highQualityDownsample:)`](transformed(by_highqualitydownsample_)~7e750c.md)
- [`cropped(to:)`](cropped(to_)~ea93f1.md) — Returns a new image with a cropped portion of the original image.
- [`oriented(forExifOrientation:)`](oriented(forexiforientation_)~f78506.md) — Returns a new image created by transforming the original image to the specified EXIF orientation.
- [`clampedToExtent()`](clampedtoextent().md) — Returns a new image created by making the pixel colors along its edges extend infinitely in all directions.
- [`clamped(to:)`](clamped(to_)~7ee3ec.md) — Returns a new image created by cropping to a specified area, then making the pixel colors along the edges of the cropped image extend infinitely in all directions.
- [`composited(over:)`](composited(over_)~2d13e5.md) — Returns a new image created by compositing the original image over the specified destination image.
- [`convertingWorkingSpaceToLab()`](convertingworkingspacetolab().md)
- [`convertingLabToWorkingSpace()`](convertinglabtoworkingspace().md)
- [`matchedToWorkingSpace(from:)`](matchedtoworkingspace(from_)~985918.md) — Returns a new image created by color matching from the specified color space to the context’s working color space.
- [`matchedFromWorkingSpace(to:)`](matchedfromworkingspace(to_)~983cdb.md) — Returns a new image created by color matching from the context’s working color space to the specified color space.
- [`premultiplyingAlpha()`](premultiplyingalpha().md) — Returns a new image created by multiplying the image’s RGB values by its alpha values.
- [`unpremultiplyingAlpha()`](unpremultiplyingalpha().md) — Returns a new image created by dividing the image’s RGB values by its alpha values.
