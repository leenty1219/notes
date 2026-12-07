---
title: "redEyeOn"
path: /documentation/corespotlight/cssearchableitemattributeset/redeyeon
url: https://developer.apple.com/documentation/corespotlight/cssearchableitemattributeset/redeyeon
kind: property
module: Core Spotlight
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+"
---

# redEyeOn

*Instance Property*

A value that indicates if the camera used red-eye reduction when capturing the image.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+

```swift
var redEyeOn: NSNumber? { get set }
```

## Discussion

When the value of this property is 0, no red-eye reduction was used; when the value is 1, red-eye reduction was used.

## See Also

### Describing images

- [`isoSpeed`](isospeed.md) — The ISO speed setting at the time the camera captured the image.
- [`acquisitionMake`](acquisitionmake.md) — The manufacturer of the device that captured the image.
- [`acquisitionModel`](acquisitionmodel.md) — The model of the device that captured the image.
- [`aperture`](aperture.md) — The size of the lens aperture at the time the camera captured the image, as a log-scale APEX value.
- [`bitsPerSample`](bitspersample.md) — The number of bits per sample.
- [`cameraOwner`](cameraowner.md) — The owner of the camera that captured the image.
- [`colorSpace`](colorspace.md) — The color space model the image uses, such as RGB, CMYK, YUV, or YCbCr.
- [`flashOn`](flashon.md) — A value that indicates if the camera used a flash to capture the image.
- [`focalLength`](focallength.md) — The actual focal length of the lens, in millimeters.
- [`focalLength35mm`](focallength35mm.md) — A value that indicates if the focal length is 35mm.
- [`layerNames`](layernames.md) — An array that contains the names of the various layers in the file.
- [`lensModel`](lensmodel.md) — The model of the lens that captured the image.
- [`orientation`](orientation.md) — The orientation of the data.
- [`pixelCount`](pixelcount.md) — The total number of pixels in the image.
- [`pixelHeight`](pixelheight.md) — The height of the item, such as image or video frame height, in pixels.
