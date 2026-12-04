---
title: "CTGlyphInfo"
path: /documentation/coretext/ctglyphinfo
url: https://developer.apple.com/documentation/coretext/ctglyphinfo
kind: class
module: Core Text
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CTGlyphInfo

*Class*

Override a font’s specified mapping from Unicode to the glyph ID.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
class CTGlyphInfo
```

## Topics

### Getting the GlyphInfo Type

- [`CTGlyphInfoGetTypeID()`](ctglyphinfogettypeid().md) — Returns the Core Foundation type identifier of the glyph info object

### Creating GlyphInfo Objects

- [`CTGlyphInfoCreateWithGlyphName(_:_:_:)`](ctglyphinfocreatewithglyphname(______)~743146.md) — Creates an immutable glyph info object with a glyph name.
- [`CTGlyphInfoCreateWithGlyph(_:_:_:)`](ctglyphinfocreatewithglyph(______)~9a574d.md) — Creates an immutable glyph info object with a glyph index.
- [`CTGlyphInfoCreateWithCharacterIdentifier(_:_:_:)`](ctglyphinfocreatewithcharacteridentifier(______)~e6035b.md) — Creates an immutable glyph info object with a character identifier.

### Getting GlyphInfo Data

- [`CTGlyphInfoGetGlyphName(_:)`](ctglyphinfogetglyphname(__)~610c91.md) — Retrieves the glyph name for a glyph info object, if that object exists.
- [`CTGlyphInfoGetCharacterIdentifier(_:)`](ctglyphinfogetcharacteridentifier(__)~dffc10.md) — Gets the character identifier for a glyph info object.
- [`CTGlyphInfoGetCharacterCollection(_:)`](ctglyphinfogetcharactercollection(__)~a834ea.md) — Gets the character collection for a glyph info object.
- [`CTGlyphInfoGetGlyph(_:)`](ctglyphinfogetglyph(__)~207bc4.md) — Retrieves the glyph for a glyph info, if that object exists.

### Constants

- [`CTCharacterCollection`](ctcharactercollection.md) — Constants that specify character collections.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.

## See Also

### Opaque Types

- [`CTFont`](ctfont.md) — A font object.
- [`CTFontCollection`](ctfontcollection.md) — A font collection.
- [`CTFontDescriptor`](ctfontdescriptor.md) — A font descriptor.
- [`CTFrame`](ctframe.md) — A frame.
- [`CTFramesetter`](ctframesetter.md) — Generate text frames.
- [`CTLine`](ctline.md) — A line of text.
- [`CTParagraphStyle`](ctparagraphstyle.md) — Paragraph or ruler attributes in an attributed string.
- [`CTRun`](ctrun.md) — A glyph run.
- [`CTRunDelegate`](ctrundelegate.md) — A run delegate.
- [`CTTextTab`](cttexttab.md) — A tab in a paragraph style, storing an alignment type and location.
- [`CTTypesetter`](cttypesetter.md) — A typesetter which performs line layout.
