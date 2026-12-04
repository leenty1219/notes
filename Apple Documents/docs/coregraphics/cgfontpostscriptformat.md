---
title: "CGFontPostScriptFormat"
path: /documentation/coregraphics/cgfontpostscriptformat
url: https://developer.apple.com/documentation/coregraphics/cgfontpostscriptformat
kind: enum
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CGFontPostScriptFormat

*Enumeration*

Possible formats for a PostScript font subset.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
enum CGFontPostScriptFormat
```

## Topics

### Constants

- [`CGFontPostScriptFormat.type1`](cgfontpostscriptformat/type1.md) — A Type 1 font format.
- [`CGFontPostScriptFormat.type3`](cgfontpostscriptformat/type3.md) — A Type 3 PostScript format.
- [`CGFontPostScriptFormat.type42`](cgfontpostscriptformat/type42.md) — A constant representing a Type 42 font format.

### Initializers

- [`init(rawValue:)`](cgfontpostscriptformat/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Working with PostScript Fonts

- [`postScriptName`](cgfont/postscriptname.md) — Obtains the PostScript name of a font.
- [`canCreatePostScriptSubset(_:)`](cgfont/cancreatepostscriptsubset(__)~4078a7.md) — Determines whether Core Graphics can create a subset of the font in PostScript format.
- [`createPostScriptSubset(subsetName:format:glyphs:count:encoding:)`](cgfont/createpostscriptsubset(subsetname_format_glyphs_count_encoding_)~b49d16.md) — Creates a subset of the font in the specified PostScript format.
- [`createPostScriptEncoding(encoding:)`](cgfont/createpostscriptencoding(encoding_)~1777a7.md) — Creates a PostScript encoding of a font.
