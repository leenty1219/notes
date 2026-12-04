---
title: "cropped(to:)"
path: /documentation/coreimage/ciimage/cropped(to:)
url: https://developer.apple.com/documentation/coreimage/ciimage/cropped(to:)
kind: method
module: Core Image
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+"
---

# cropped(to:)

*Instance Method*

Returns a new image with a cropped portion of the original image.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+

```swift
func cropped(to rect: CGRect) -> CIImage
```

## Parameters

- `rect`: The rectangle, in image coordinates, to which to crop the image.

## Return Value

An image object cropped to the specified rectangle.

## Discussion

![Butterfly photo with background cropped out](https://developer.apple.com/images/com.apple.coreimage/media-2951307@2x.png)

## Discussion

Due to Core Image’s coordinate system mismatch with [UIKit](https://developer.apple.com/library/archive/releasenotes/General/WhatsNewIniOS/Articles/iOS5.html#//apple_ref/doc/uid/TP30915195-SW41), this filtering approach may yield unexpected results when displayed in a [`UIImageView`](../../uikit/uiimageview.md) with [`contentMode`](../../uikit/uiview/contentmode-swift.property.md). Be sure to back it with a [`cgImage`](cgimage.md) so that it handles [`contentMode`](../../uikit/uiview/contentmode-swift.property.md) properly.

```swift
CIContext* context = [CIContext context];
CGImageRef cgCroppedImage = [context createCGImage:ciCroppedImage fromRect:ciCroppedImage.extent];
UIImage* croppedImage = [UIImage imageWithCGImage:cgCroppedImage];
CGImageRelease(cgCroppedImage);
```

If you are displaying or processing your image primarily as a [`CGImage`](../../coregraphics/cgimage.md) or [`UIImage`](../../uikit/uiimage.md), with no additional Core Image application, consider cropping in Core Graphics using the [`cropping(to:)`](../../coregraphics/cgimage/cropping(to_)~6d9d22.md) function to save processing overhead from conversion of images to [`CIImage`](../ciimage.md).  It makes most sense to use [`cropped(to:)`](cropped(to_)~ea93f1.md) when you already have [`CIImage`](../ciimage.md) in your pipeline.

## See Also

### Creating an Image by Modifying an Existing Image

- [`applyingFilter(_:parameters:)`](applyingfilter(__parameters_)~9a6447.md) — Returns a new image created by applying a filter to the original image with the specified name and parameters.
- [`applyingFilter(_:)`](applyingfilter(__)~1d432a.md) — Applies the filter to an image and returns the output.
- [`transformed(by:)`](transformed(by_)~579fe2.md) — Returns a new image that represents the original image after applying an affine transform.
- [`transformed(by:highQualityDownsample:)`](transformed(by_highqualitydownsample_)~7e750c.md)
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
