---
title: "composited(over:)"
path: /documentation/coreimage/ciimage/composited(over:)
url: https://developer.apple.com/documentation/coreimage/ciimage/composited(over:)
kind: method
module: Core Image
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+"
---

# composited(over:)

*Instance Method*

Returns a new image created by compositing the original image over the specified destination image.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+

```swift
func composited(over dest: CIImage) -> CIImage
```

## Parameters

- `dest`: An image to serve as the destination of the compositing operation.

## Return Value

An image object representing the result of the compositing operation.

## Discussion

Calling this method is equivalent to using the [CISourceOverCompositing](https://developer.apple.com/library/archive/documentation/GraphicsImaging/Reference/CoreImageFilterReference/index.html#//apple_ref/doc/filter/ci/CISourceOverCompositing) filter. To use other compositing operations and blending modes, create a [`CIFilter`](../cifilter-swift.class.md) object using one of the built-in filters from the [CICategoryCompositeOperation](https://developer.apple.com/library/archive/documentation/GraphicsImaging/Reference/CoreImageFilterReference/index.html#//apple_ref/doc/uid/TP30000136-SW71) category. For details, see [Core Image Filter Reference](https://developer.apple.com/library/archive/documentation/GraphicsImaging/Reference/CoreImageFilterReference/index.html#//apple_ref/doc/uid/TP40004346).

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
- [`convertingWorkingSpaceToLab()`](convertingworkingspacetolab().md)
- [`convertingLabToWorkingSpace()`](convertinglabtoworkingspace().md)
- [`matchedToWorkingSpace(from:)`](matchedtoworkingspace(from_)~985918.md) — Returns a new image created by color matching from the specified color space to the context’s working color space.
- [`matchedFromWorkingSpace(to:)`](matchedfromworkingspace(to_)~983cdb.md) — Returns a new image created by color matching from the context’s working color space to the specified color space.
- [`premultiplyingAlpha()`](premultiplyingalpha().md) — Returns a new image created by multiplying the image’s RGB values by its alpha values.
- [`unpremultiplyingAlpha()`](unpremultiplyingalpha().md) — Returns a new image created by dividing the image’s RGB values by its alpha values.
- [`settingAlphaOne(in:)`](settingalphaone(in_)~ce3b95.md) — Returns a new image created by setting all alpha values to 1.0 within the specified rectangle and to 0.0 outside of that area.
