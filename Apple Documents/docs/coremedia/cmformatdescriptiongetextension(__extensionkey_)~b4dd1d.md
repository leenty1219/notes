---
title: "CMFormatDescriptionGetExtension(_:extensionKey:)"
path: /documentation/coremedia/cmformatdescriptiongetextension(_:extensionkey:)
url: https://developer.apple.com/documentation/coremedia/cmformatdescriptiongetextension(_:extensionkey:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMFormatDescriptionGetExtension(_:extensionKey:)

*Function*

Returns an extension from the format description by using an extension key.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMFormatDescriptionGetExtension(_ desc: CMFormatDescription, extensionKey: CFString) -> CFPropertyList?
```

## Parameters

- `desc`: The `CMFormatDescription` to examine.
- `extensionKey`: The key of the extension to return. May not be `NULL`.

## Return Value

An extension, or `NULL` if it doesn’t exist.

## Discussion

The extension is always a valid property list object. This means that it will be either a `CFNumber`, `CFString`, `CFBoolean`, `CFArray`, `CFDictionary`, `CFDate`, or `CFData`. If it’s a `CFDictionary`, the keys will all be `CFStrings`. The extension this function returns is not retained by this call, so it’s only valid as long as the `CMFormatDescription` is valid — retain it to keep it longer.

## See Also

### Inspecting Format Descriptions

- [`CMFormatDescriptionGetMediaType(_:)`](cmformatdescriptiongetmediatype(__)~800942.md) — Returns the media type of a format description.
- [`CMFormatDescriptionGetMediaSubType(_:)`](cmformatdescriptiongetmediasubtype(__)~b7cad8.md) — Returns the media subtype of a format description.
- [`CMFormatDescriptionGetExtensions(_:)`](cmformatdescriptiongetextensions(__)~147a61.md) — Returns all of the extensions for a format description.
- [`CMFormatDescriptionGetTypeID()`](cmformatdescriptiongettypeid().md) — Returns the Core Foundation type identifier that identifies format description objects.
