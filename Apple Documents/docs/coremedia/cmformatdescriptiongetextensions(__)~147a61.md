---
title: "CMFormatDescriptionGetExtensions(_:)"
path: /documentation/coremedia/cmformatdescriptiongetextensions(_:)
url: https://developer.apple.com/documentation/coremedia/cmformatdescriptiongetextensions(_:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMFormatDescriptionGetExtensions(_:)

*Function*

Returns all of the extensions for a format description.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMFormatDescriptionGetExtensions(_ desc: CMFormatDescription) -> CFDictionary?
```

## Parameters

- `desc`: The `CMFormatDescription` to examine.

## Return Value

An immutable dictionary that contains all the extensions of the `CMFormatDescription`.  May be `NULL`.

## Discussion

If there are no extensions, the function returns `NULL`. Extensions dictionaries are valid property list objects.  This means that dictionary keys are all `CFStrings`, and the values are all either `CFNumber`, `CFString`, `CFBoolean`, `CFArray`, `CFDictionary`, `CFDate`, or `CFData`. The returned dictionary is not retained by this call, so clients are required to retain it if they need to keep it longer.

## See Also

### Inspecting Format Descriptions

- [`CMFormatDescriptionGetMediaType(_:)`](cmformatdescriptiongetmediatype(__)~800942.md) — Returns the media type of a format description.
- [`CMFormatDescriptionGetMediaSubType(_:)`](cmformatdescriptiongetmediasubtype(__)~b7cad8.md) — Returns the media subtype of a format description.
- [`CMFormatDescriptionGetExtension(_:extensionKey:)`](cmformatdescriptiongetextension(__extensionkey_)~b4dd1d.md) — Returns an extension from the format description by using an extension key.
- [`CMFormatDescriptionGetTypeID()`](cmformatdescriptiongettypeid().md) — Returns the Core Foundation type identifier that identifies format description objects.
