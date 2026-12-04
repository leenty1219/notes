---
title: "CMFormatDescriptionGetTypeID()"
path: /documentation/coremedia/cmformatdescriptiongettypeid()
url: https://developer.apple.com/documentation/coremedia/cmformatdescriptiongettypeid()
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMFormatDescriptionGetTypeID()

*Function*

Returns the Core Foundation type identifier that identifies format description objects.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMFormatDescriptionGetTypeID() -> CFTypeID
```

## Discussion

You can check if a `CFTypeRef` object is a `CMFormatDescription` by comparing CFGetTypeID(object) with `CMFormatDescriptionGetTypeID`().

## See Also

### Inspecting Format Descriptions

- [`CMFormatDescriptionGetMediaType(_:)`](cmformatdescriptiongetmediatype(__)~800942.md) — Returns the media type of a format description.
- [`CMFormatDescriptionGetMediaSubType(_:)`](cmformatdescriptiongetmediasubtype(__)~b7cad8.md) — Returns the media subtype of a format description.
- [`CMFormatDescriptionGetExtension(_:extensionKey:)`](cmformatdescriptiongetextension(__extensionkey_)~b4dd1d.md) — Returns an extension from the format description by using an extension key.
- [`CMFormatDescriptionGetExtensions(_:)`](cmformatdescriptiongetextensions(__)~147a61.md) — Returns all of the extensions for a format description.
