---
title: "CTGlyphInfoCreateWithCharacterIdentifier(_:_:_:)"
path: /documentation/coretext/ctglyphinfocreatewithcharacteridentifier(_:_:_:)
url: https://developer.apple.com/documentation/coretext/ctglyphinfocreatewithcharacteridentifier(_:_:_:)
kind: func
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTGlyphInfoCreateWithCharacterIdentifier(_:_:_:)

*Function*

Creates an immutable glyph info object with a character identifier.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTGlyphInfoCreateWithCharacterIdentifier(_ cid: CGFontIndex, _ collection: CTCharacterCollection, _ baseString: CFString) -> CTGlyphInfo?
```

## Parameters

- `cid`: A character identifier.
- `collection`: A character collection identifier.
- `baseString`: The part of the string the returned object is intended to override.

## Return Value

A valid reference to an immutable CTGlyphInfo object if glyph info creation was successful; otherwise, `NULL`.

## Discussion

This function creates an immutable glyph info object for a character identifier and a character collection.

## See Also

### Creating GlyphInfo Objects

- [`CTGlyphInfoCreateWithGlyphName(_:_:_:)`](ctglyphinfocreatewithglyphname(______)~743146.md) — Creates an immutable glyph info object with a glyph name.
- [`CTGlyphInfoCreateWithGlyph(_:_:_:)`](ctglyphinfocreatewithglyph(______)~9a574d.md) — Creates an immutable glyph info object with a glyph index.
