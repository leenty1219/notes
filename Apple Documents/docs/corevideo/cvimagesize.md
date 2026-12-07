---
title: "CVImageSize"
path: /documentation/corevideo/cvimagesize
url: https://developer.apple.com/documentation/corevideo/cvimagesize
kind: struct
module: Core Video
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# CVImageSize

*Structure*

Size of image buffer expressed as pixel count.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
struct CVImageSize
```

## Overview

This should be used when the sizes must be specified as exact integer width & height. Otherwise, prefer `CGSize` as it is more widely used.

## Topics

### Initializers

- [`init(_:rounded:)`](cvimagesize/init(__rounded_)~3bd718.md) — Convert `CGSize` to [`CVImageSize`](cvimagesize.md) using the given rounding rule.
- [`init(width:height:)`](cvimagesize/init(width_height_)~e574d3.md) — Create an instance with given width and height

### Instance Properties

- [`height`](cvimagesize/height.md) — Image height in pixels
- [`width`](cvimagesize/width.md) — Image width in pixels

### Type Properties

- [`zero`](cvimagesize/zero.md) — Size with zero width and height

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Data types

- [`CVImageBuffer`](cvimagebuffer.md) — A reference to a Core Video image buffer.
- [`CVImageBufferOriginPosition`](cvimagebufferoriginposition.md)
- [`CVImageCleanAperture`](cvimagecleanaperture.md) — An image’s clean aperture is a region of video to display.
- [`CVImagePixelAspectRatio`](cvimagepixelaspectratio.md) — Aspect ratio of each pixel in the image buffer.
- [`CVImageDisplayMaskRectangle`](cvimagedisplaymaskrectangle.md) — Specifies the rectangular display area within the image.
- [`CVImageStereoDisplayMaskRectangle`](cvimagestereodisplaymaskrectangle.md) — Specifies the rectangular display area within a view of stereo image.
- [`CVImageChromaField`](cvimagechromafield.md) — Information about chroma field in the 2VUY format image data.
