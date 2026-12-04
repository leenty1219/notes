---
title: "CMFormatDescriptionGetMediaSubType(_:)"
path: /documentation/coremedia/cmformatdescriptiongetmediasubtype(_:)
url: https://developer.apple.com/documentation/coremedia/cmformatdescriptiongetmediasubtype(_:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMFormatDescriptionGetMediaSubType(_:)

*Function*

Returns the media subtype of a format description.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMFormatDescriptionGetMediaSubType(_ desc: CMFormatDescription) -> FourCharCode
```

## Parameters

- `desc`: The `CMFormatDescription` to examine.

## Return Value

A media type that identifies the subtype of the `CMFormatDescription`.

## Discussion

For audio streams, the media subtype is the `asbd.mFormatID`. For video streams, the media subtype is the video codec type. For muxed streams, it’s the format of the muxed stream.

For example, the function returns `aac` for a description of an AAC audio stream, `avc1` for a description of an H.264 video stream, and `mp2t` for a description of an MPEG-2 transport (muxed) stream.  If a media stream doesn’t have subtypes, this API may return `0`.

## See Also

### Inspecting Format Descriptions

- [`CMFormatDescriptionGetMediaType(_:)`](cmformatdescriptiongetmediatype(__)~800942.md) — Returns the media type of a format description.
- [`CMFormatDescriptionGetExtension(_:extensionKey:)`](cmformatdescriptiongetextension(__extensionkey_)~b4dd1d.md) — Returns an extension from the format description by using an extension key.
- [`CMFormatDescriptionGetExtensions(_:)`](cmformatdescriptiongetextensions(__)~147a61.md) — Returns all of the extensions for a format description.
- [`CMFormatDescriptionGetTypeID()`](cmformatdescriptiongettypeid().md) — Returns the Core Foundation type identifier that identifies format description objects.
