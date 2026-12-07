---
title: "CMFormatDescriptionGetMediaType(_:)"
path: /documentation/coremedia/cmformatdescriptiongetmediatype(_:)
url: https://developer.apple.com/documentation/coremedia/cmformatdescriptiongetmediatype(_:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMFormatDescriptionGetMediaType(_:)

*Function*

Returns the media type of a format description.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMFormatDescriptionGetMediaType(_ desc: CMFormatDescription) -> CMMediaType
```

## Parameters

- `desc`: A `CMFormatDescription` to examine.

## Return Value

A media type that identifies the format description.

## Discussion

For example, this function returns [`kCMMediaType_Audio`](kcmmediatype_audio.md) for a description of an audio stream.

## See Also

### Inspecting Format Descriptions

- [`CMFormatDescriptionGetMediaSubType(_:)`](cmformatdescriptiongetmediasubtype(__)~b7cad8.md) — Returns the media subtype of a format description.
- [`CMFormatDescriptionGetExtension(_:extensionKey:)`](cmformatdescriptiongetextension(__extensionkey_)~b4dd1d.md) — Returns an extension from the format description by using an extension key.
- [`CMFormatDescriptionGetExtensions(_:)`](cmformatdescriptiongetextensions(__)~147a61.md) — Returns all of the extensions for a format description.
- [`CMFormatDescriptionGetTypeID()`](cmformatdescriptiongettypeid().md) — Returns the Core Foundation type identifier that identifies format description objects.
