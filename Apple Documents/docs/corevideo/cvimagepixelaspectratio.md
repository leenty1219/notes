---
title: "CVImagePixelAspectRatio"
path: /documentation/corevideo/cvimagepixelaspectratio
url: https://developer.apple.com/documentation/corevideo/cvimagepixelaspectratio
kind: struct
module: Core Video
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# CVImagePixelAspectRatio

*Structure*

Aspect ratio of each pixel in the image buffer.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
@frozen struct CVImagePixelAspectRatio
```

## Topics

### Initializers

- [`init(horizontalSpacing:verticalSpacing:)`](cvimagepixelaspectratio/init(horizontalspacing_verticalspacing_)~b78c66.md)

### Instance Properties

- [`horizontalSpacing`](cvimagepixelaspectratio/horizontalspacing.md) — The horizontal component of the image buffer aspect ratio.
- [`verticalSpacing`](cvimagepixelaspectratio/verticalspacing.md) — The vertical component of the image buffer aspect ratio.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`CVAttachmentValueRepresentable`](cvattachmentvaluerepresentable.md) — Allows Swift types to be used as buffer attachment value.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Data types

- [`CVImageBuffer`](cvimagebuffer.md) — A reference to a Core Video image buffer.
- [`CVImageSize`](cvimagesize.md) — Size of image buffer expressed as pixel count.
- [`CVImageBufferOriginPosition`](cvimagebufferoriginposition.md)
- [`CVImageCleanAperture`](cvimagecleanaperture.md) — An image’s clean aperture is a region of video to display.
- [`CVImageDisplayMaskRectangle`](cvimagedisplaymaskrectangle.md) — Specifies the rectangular display area within the image.
- [`CVImageStereoDisplayMaskRectangle`](cvimagestereodisplaymaskrectangle.md) — Specifies the rectangular display area within a view of stereo image.
- [`CVImageChromaField`](cvimagechromafield.md) — Information about chroma field in the 2VUY format image data.
