---
title: "CVAttachmentValueRepresentable"
path: /documentation/corevideo/cvattachmentvaluerepresentable
url: https://developer.apple.com/documentation/corevideo/cvattachmentvaluerepresentable
kind: protocol
module: Core Video
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# CVAttachmentValueRepresentable

*Protocol*

Allows Swift types to be used as buffer attachment value.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
protocol CVAttachmentValueRepresentable
```

## Overview

A type conforming to this protocol can be used as value for an attachment key. The [`CVAttachmentRawValue`](cvattachmentrawvalue.md) type facilitates conversion to and from raw attachment values. Conformances of standard Swift type to this protocol are provided in CoreVideo framework. Implementing this protocol for a custom struct is as simple as:

```swift
struct MyStruct {
	var number: Int
	var tags: [String]
}

extension MyStruct: CVAttachmentValueRepresentable {
	static func makeFromRawAttachmentValue(_ repr: CVAttachmentRawValue) -> Self? {
		guard let number: Int = repr["number"], tags: [String] = repr["tags"] else { return nil }
		return .init(number: number, tags: tags)
	}

	var rawAttachmentValueRepresentation: CVAttachmentRawValue {
		["number": self.number, "tags": self.tags]
	}
}
```

Default implementation is provided for `RawRepresentable` protocol where RawValue conforms to this protocol. This allow enumeration with raw values to conform to [`CVAttachmentValueRepresentable`](cvattachmentvaluerepresentable.md) protocol without a custom implementation.

## Topics

### Instance Properties

- [`rawAttachmentValueRepresentation`](cvattachmentvaluerepresentable/rawattachmentvaluerepresentation.md)

### Type Methods

- [`makeFromRawAttachmentValue(_:)`](cvattachmentvaluerepresentable/makefromrawattachmentvalue(__)~9ae139.md)

## Relationships

### Conforming Types

- [`CVImageAlphaChannelMode`](cvimagealphachannelmode.md)
- [`CVImageChromaField`](cvimagechromafield.md) — Information about chroma field in the 2VUY format image data.
- [`CVImageChromaField.ChromaSubsampling`](cvimagechromafield/chromasubsampling.md) — Original format of subsampled data in the image buffer before conversion to 422/2vuy format.
- [`CVImageChromaField.FieldLocation`](cvimagechromafield/fieldlocation-swift.enum.md) — Indicates chroma sample location for progressive-scan & interlaced image data.
- [`CVImageChromaField.SampleLocation`](cvimagechromafield/samplelocation.md) — Indicates the locations of the chroma sample in the image buffer.
- [`CVImageCleanAperture`](cvimagecleanaperture.md) — An image’s clean aperture is a region of video to display.
- [`CVImageColorPrimaries`](cvimagecolorprimaries.md) — Color primaries describe the gamut used for the rendering intent of an image.
- [`CVImageDisplayMaskRectangle`](cvimagedisplaymaskrectangle.md) — Specifies the rectangular display area within the image.
- [`CVImageFieldDetail`](cvimagefielddetail.md)
- [`CVImageLogTransferFunction`](cvimagelogtransferfunction.md) — Identifies the specific log curve transfer function or gamma of the content.
- [`CVImagePixelAspectRatio`](cvimagepixelaspectratio.md) — Aspect ratio of each pixel in the image buffer.
- [`CVImageStereoDisplayMaskRectangle`](cvimagestereodisplaymaskrectangle.md) — Specifies the rectangular display area within a view of stereo image.
- [`CVImageTransferFunction`](cvimagetransferfunction.md) — The transfer function describes the tonality of an image for use in color matching operations. This value is used along with a color primaries gamut [`CVImageColorPrimaries`](cvimagecolorprimaries.md). Most apps should use the [`CVImageT...
- [`CVImageYCbCrMatrix`](cvimageycbcrmatrix.md) — Indicates color matrix used for converting image buffer from YCbCr to RGB.
- [`CVProResRawMetadata`](cvproresrawmetadata.md) — Metadata associated with ProRes RAW images.
- [`CVProResRawMetadata.RecommendedCrop`](cvproresrawmetadata/recommendedcrop-swift.struct.md) — Recommended pixels to discard in the image after raw conversion.
- [`CVSenselArrayPattern`](cvsenselarraypattern.md) — Pattern indicating sensel arrangement.
- [`CVSenselSitingOffsets`](cvsenselsitingoffsets.md) — Siting offsets, relative to pixel center, of individual sensels/components constituting each pixel.

## See Also

### Protocols

- [`CVBufferRepresentable`](cvbufferrepresentable.md) — CVBufferRepresentable protocol is a sealed protocol intended to be implemented by the types in CoreVideo framework. This protocol facilitates Swift types that wrap a value of CVBuffer type.
- [`CVAttachmentKeyDefinitions`](cvattachmentkeydefinitions.md) — Marks a type as a collection of attachment keys for an attachment bearer.
- [`CVAttachmentModePreference`](cvattachmentmodepreference.md) — Defines preferred mode for an attachment key.
