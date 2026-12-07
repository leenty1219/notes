---
title: "applyingFilter(_:parameters:)"
path: /documentation/coreimage/ciimage/applyingfilter(_:parameters:)
url: https://developer.apple.com/documentation/coreimage/ciimage/applyingfilter(_:parameters:)
kind: method
module: Core Image
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+"
---

# applyingFilter(_:parameters:)

*Instance Method*

Returns a new image created by applying a filter to the original image with the specified name and parameters.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+

```swift
func applyingFilter(_ filterName: String, parameters params: [String : Any]) -> CIImage
```

## Parameters

- `filterName`: The name of the filter to apply, as used when creating a [`CIFilter`](../cifilter-swift.class.md) instance with the [`init(name:)`](../cifilter-swift.class/init(name_)~532708.md) method.
- `params`: A dictionary whose key-value pairs are set as input values to the filter. Each key is a constant that specifies the name of an input parameter for the filter, and the corresponding value is the value for that parameter. See [Core Image Filter Reference](https://developer.apple.com/library/archive/documentation/GraphicsImaging/Reference/CoreImageFilterReference/index.html#//apple_ref/doc/uid/TP40004346) for built-in filters and their allowed parameters.

## Return Value

An image object representing the result of applying the filter.

## Discussion

Calling this method is equivalent to the following sequence of steps:

1. Creating a [`CIFilter`](../cifilter-swift.class.md) instance
2. Setting the original image as the filter’s `inputImage` parameter
3. Setting the remaining filter parameters from the `params` dictionary
4. Retrieving the [`outputImage`](../cifilter-swift.class/outputimage.md) object from the filter

> **Important**
>
>  This method, though convenient, is inefficient if used multiple times in succession. Achieve better performance by chaining filters without asking for the outputs of individual filters. For more information, see [Processing an Image Using Built-in Filters](../processing-an-image-using-built-in-filters.md).

## See Also

### Creating an Image by Modifying an Existing Image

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
- [`settingAlphaOne(in:)`](settingalphaone(in_)~ce3b95.md) — Returns a new image created by setting all alpha values to 1.0 within the specified rectangle and to 0.0 outside of that area.
