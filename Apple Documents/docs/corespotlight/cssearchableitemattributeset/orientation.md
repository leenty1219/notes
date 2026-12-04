---
title: "orientation"
path: /documentation/corespotlight/cssearchableitemattributeset/orientation
url: https://developer.apple.com/documentation/corespotlight/cssearchableitemattributeset/orientation
kind: property
module: Core Spotlight
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+"
---

# orientation

*Instance Property*

The orientation of the data.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+

```swift
var orientation: NSNumber? { get set }
```

## Discussion

When the value of this property is 1, the orientation is portrait; when the value is 0, the orientation is landscape.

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
- [`pixelCount`](pixelcount.md) — The total number of pixels in the image.
- [`pixelHeight`](pixelheight.md) — The height of the item, such as image or video frame height, in pixels.
- [`pixelWidth`](pixelwidth.md) — The width of the item, such as image or video frame width, in pixels.
