---
title: "oriented(forExifOrientation:)"
path: /documentation/coreimage/ciimage/oriented(forexiforientation:)
url: https://developer.apple.com/documentation/coreimage/ciimage/oriented(forexiforientation:)
kind: method
module: Core Image
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+"
---

# oriented(forExifOrientation:)

*Instance Method*

Returns a new image created by transforming the original image to the specified EXIF orientation.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+

```swift
func oriented(forExifOrientation orientation: Int32) -> CIImage
```

## Parameters

- `orientation`: An integer specifying an image orientation according to the EXIF specification. For details, see [`kCGImagePropertyOrientation`](../../imageio/kcgimagepropertyorientation.md).

## Return Value

An image object representing the result of rotating or mirroring the image to the target orientation.

## Discussion

This method determines and then applies the transformation needed to reorient the image to the specified orientation. If you plan to also apply other transformations, you can retrieve the transformation this method would use by calling the [`orientationTransform(forExifOrientation:)`](orientationtransform(forexiforientation_)~508ca6.md) method.

## See Also

### Creating an Image by Modifying an Existing Image

- [`applyingFilter(_:parameters:)`](applyingfilter(__parameters_)~9a6447.md) — Returns a new image created by applying a filter to the original image with the specified name and parameters.
- [`applyingFilter(_:)`](applyingfilter(__)~1d432a.md) — Applies the filter to an image and returns the output.
- [`transformed(by:)`](transformed(by_)~579fe2.md) — Returns a new image that represents the original image after applying an affine transform.
- [`transformed(by:highQualityDownsample:)`](transformed(by_highqualitydownsample_)~7e750c.md)
- [`cropped(to:)`](cropped(to_)~ea93f1.md) — Returns a new image with a cropped portion of the original image.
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
