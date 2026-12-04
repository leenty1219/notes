---
title: "CMFormatDescription"
path: /documentation/coremedia/cmformatdescription
url: https://developer.apple.com/documentation/coremedia/cmformatdescription
kind: class
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMFormatDescription

*Class*

An object that describes a media format descriptor.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
class CMFormatDescription
```

## Overview

A `CMFormatDescription` object is an object that describes media types (audio, video, muxed, and so on).

## Topics

### Inspecting Format Descriptions

- [`audioFormatList`](cmformatdescription/audioformatlist.md) — The audio format list items that describe the audio formats.
- [`audioStreamBasicDescription`](cmformatdescription/audiostreambasicdescription.md) — The audio stream description.
- [`audioChannelLayout`](cmformatdescription/audiochannellayout.md) — The audio channel layout.
- [`dimensions`](cmformatdescription/dimensions.md) — The encoded pixels not including the pixel aspect ratio or clean aperture tags.
- [`extensions`](cmformatdescription/extensions-swift.property.md) — A dictionary that contains all of the extensions.
- [`frameDuration`](cmformatdescription/frameduration.md) — The duration of each frame.
- [`frameQuanta`](cmformatdescription/framequanta.md) — The frames per second for the time code, or the frame per tick for counter mode.
- [`identifiers`](cmformatdescription/identifiers.md) — An array of metadata identifiers.
- [`magicCookie`](cmformatdescription/magiccookie.md) — A copy of the magic cookie, if any.
- [`mediaSubType`](cmformatdescription/mediasubtype-swift.property.md) — The media subtype.
- [`mediaType`](cmformatdescription/mediatype-swift.property.md) — The media type.
- [`mostCompatibleFormat`](cmformatdescription/mostcompatibleformat.md) — The most compatible audio format list item.
- [`nalUnitHeaderLength`](cmformatdescription/nalunitheaderlength.md) — The size, in bytes, of the unit length field in an AVC or HEVC video sample or parameter set sample.
- [`parameterSets`](cmformatdescription/parametersets.md) — The parameter sets that an H.264 or HEVC format contains.
- [`richestDecodableFormat`](cmformatdescription/richestdecodableformat.md) — The audio format list item the system validates.
- [`timeCodeFlags`](cmformatdescription/timecodeflags.md) — The flags for the available time codes.
- [`tagCollections`](cmformatdescription/tagcollections.md) — The tag collections associated with this media.
- [`matchesTaggedBufferGroup(_:)`](cmformatdescription/matchestaggedbuffergroup(__)~a16c34.md) — Whether the format description matches a set of tagged buffers.

### Working with Audio Descriptions

- [`withMagicCookie(_:)`](cmformatdescription/withmagiccookie(__)~e84a46.md) — Returns the magic cookie.

### Working with Video Descriptions

- [`cleanAperture(originIsAtTopLeft:)`](cmformatdescription/cleanaperture(originisattopleft_)~174a4e.md) — Returns the clean aperture.
- [`matchesImageBuffer(_:)`](cmformatdescription/matchesimagebuffer(__)~02c198.md) — Returns a Boolean value that indicates whether the format description matches an image buffer.
- [`presentationDimensions(usePixelAspectRatio:useCleanAperture:)`](cmformatdescription/presentationdimensions(usepixelaspectratio_usecleanaperture_)~25be5a.md) — Returns the dimensions to take the pixel aspect ratio or clean aperture into account.

### Working with Metadata Descriptions

- [`keyWithLocalID(_:)`](cmformatdescription/keywithlocalid(__)~8b9540.md) — Returns the metadata for the local identifier you specify.

### Working with Text Descriptions

- [`defaultStyle()`](cmformatdescription/defaultstyle().md) — Returns the default text style.
- [`defaultTextBox(originIsAtTopLeft:heightOfTextTrack:)`](cmformatdescription/defaulttextbox(originisattopleft_heightoftexttrack_)~5821f9.md) — Returns the default text box.
- [`displayFlags()`](cmformatdescription/displayflags().md) — Returns the display mode flags for the text media.
- [`fontName(localFontID:)`](cmformatdescription/fontname(localfontid_)~08dd03.md) — Returns the font name for the local font identifier.
- [`justification()`](cmformatdescription/justification().md) — Returns the horizontal and vertical justification.

### Comparing Format Descriptions

- [`==(_:_:)`](cmformatdescription/==(____)~01cdb1.md) — Equality is derived from
- [`equalTo(_:equalityMask:)`](cmformatdescription/equalto(__equalitymask_)~d48f6b.md) — Evaluates equality for the parts of two audio format descriptions.
- [`equalTo(_:extensionKeysToIgnore:sampleDescriptionExtensionAtomKeysToIgnore:)`](cmformatdescription/equalto(__extensionkeystoignore_sampledescriptionextensionatomkeystoignore_)~e746ba.md) — Evaluates equality for the parts of two audio format descriptions, ignoring the extensions you specify.

### Errors

- [`CMFormatDescription.Error`](cmformatdescription/error.md) — A type that describes format description errors.

### Constants

- [`extensionKeysCommonWithImageBuffers`](cmformatdescription/extensionkeyscommonwithimagebuffers.md) — A constant that represents keys you use with video format description extensions and image buffers.
- [`typeID`](cmformatdescription/typeid.md) — A type identifier that corresponds to a description object.
- [`CMFormatDescription.MediaType`](cmformatdescription/mediatype-swift.struct.md) — A type that describes format description media.
- [`CMFormatDescription.MediaSubType`](cmformatdescription/mediasubtype-swift.struct.md) — A type that describes format description media subtypes.
- [`CMFormatDescription.TimeCode`](cmformatdescription/timecode.md) — A type that describes format description time codes.
- [`CMFormatDescription.EqualityMask`](cmformatdescription/equalitymask.md) — A type that describes format description equality masks.
- [`CMFormatDescription.Extensions`](cmformatdescription/extensions-swift.struct.md) — A type that describes format description extensions.
- [`CMFormatDescription.ParameterSetCollection`](cmformatdescription/parametersetcollection.md) — Collection of parameter sets in a video format description.

### Initializers

- [`init(referencing:)`](cmformatdescription/init(referencing_)~e960e6.md)

### Type Aliases

- [`CMFormatDescription.T`](cmformatdescription/t.md)

## Relationships

### Conforms To

- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Format Description Types

- [`CMAudioFormatDescription`](cmaudioformatdescription.md) — A type you use to interact with audio format descriptions.
- [`CMClosedCaptionFormatDescription`](cmclosedcaptionformatdescription.md) — A type you use to interact with closed caption format descriptions.
- [`CMMetadataFormatDescription`](cmmetadataformatdescription.md) — A type you use to interact with metadata format descriptions.
- [`CMMuxedFormatDescription`](cmmuxedformatdescription.md) — A type you use to interact with muxed format descriptions.
- [`CMTextFormatDescription`](cmtextformatdescription.md) — A type you use to interact with text format descriptions.
- [`CMTimeCodeFormatDescription`](cmtimecodeformatdescription.md) — A type you use to interact with time code format descriptions.
- [`CMVideoFormatDescription`](cmvideoformatdescription.md) — A type you use to interact with video format descriptions.
