---
title: "CVImageChromaField"
path: /documentation/corevideo/cvimagechromafield
url: https://developer.apple.com/documentation/corevideo/cvimagechromafield
kind: struct
module: Core Video
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# CVImageChromaField

*Structure*

Information about chroma field in the 2VUY format image data.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
struct CVImageChromaField
```

## Topics

### Initializers

- [`init(fieldLocation:subsampling:)`](cvimagechromafield/init(fieldlocation_subsampling_)~720899.md)

### Instance Properties

- [`fieldLocation`](cvimagechromafield/fieldlocation-swift.property.md)
- [`subsampling`](cvimagechromafield/subsampling.md)

### Enumerations

- [`CVImageChromaField.ChromaSubsampling`](cvimagechromafield/chromasubsampling.md) — Original format of subsampled data in the image buffer before conversion to 422/2vuy format.
- [`CVImageChromaField.FieldLocation`](cvimagechromafield/fieldlocation-swift.enum.md) — Indicates chroma sample location for progressive-scan & interlaced image data.
- [`CVImageChromaField.SampleLocation`](cvimagechromafield/samplelocation.md) — Indicates the locations of the chroma sample in the image buffer.

## Relationships

### Conforms To

- [`CVAttachmentValueRepresentable`](cvattachmentvaluerepresentable.md) — Allows Swift types to be used as buffer attachment value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Data types

- [`CVImageBuffer`](cvimagebuffer.md) — A reference to a Core Video image buffer.
- [`CVImageSize`](cvimagesize.md) — Size of image buffer expressed as pixel count.
- [`CVImageBufferOriginPosition`](cvimagebufferoriginposition.md)
- [`CVImageCleanAperture`](cvimagecleanaperture.md) — An image’s clean aperture is a region of video to display.
- [`CVImagePixelAspectRatio`](cvimagepixelaspectratio.md) — Aspect ratio of each pixel in the image buffer.
- [`CVImageDisplayMaskRectangle`](cvimagedisplaymaskrectangle.md) — Specifies the rectangular display area within the image.
- [`CVImageStereoDisplayMaskRectangle`](cvimagestereodisplaymaskrectangle.md) — Specifies the rectangular display area within a view of stereo image.
