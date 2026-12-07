---
title: "CVImageBufferOriginPosition"
path: /documentation/corevideo/cvimagebufferoriginposition
url: https://developer.apple.com/documentation/corevideo/cvimagebufferoriginposition
kind: enum
module: Core Video
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# CVImageBufferOriginPosition

*Enumeration*

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
enum CVImageBufferOriginPosition
```

## Topics

### Enumeration Cases

- [`CVImageBufferOriginPosition.bottomLeft`](cvimagebufferoriginposition/bottomleft.md) — Origin is located at lower left corner of the image
- [`CVImageBufferOriginPosition.topLeft`](cvimagebufferoriginposition/topleft.md) — Origin is located at upper left corner of the image

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Data types

- [`CVImageBuffer`](cvimagebuffer.md) — A reference to a Core Video image buffer.
- [`CVImageSize`](cvimagesize.md) — Size of image buffer expressed as pixel count.
- [`CVImageCleanAperture`](cvimagecleanaperture.md) — An image’s clean aperture is a region of video to display.
- [`CVImagePixelAspectRatio`](cvimagepixelaspectratio.md) — Aspect ratio of each pixel in the image buffer.
- [`CVImageDisplayMaskRectangle`](cvimagedisplaymaskrectangle.md) — Specifies the rectangular display area within the image.
- [`CVImageStereoDisplayMaskRectangle`](cvimagestereodisplaymaskrectangle.md) — Specifies the rectangular display area within a view of stereo image.
- [`CVImageChromaField`](cvimagechromafield.md) — Information about chroma field in the 2VUY format image data.
