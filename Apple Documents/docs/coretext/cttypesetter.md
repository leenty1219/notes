---
title: "CTTypesetter"
path: /documentation/coretext/cttypesetter
url: https://developer.apple.com/documentation/coretext/cttypesetter
kind: class
module: Core Text
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CTTypesetter

*Class*

A typesetter which performs line layout.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
class CTTypesetter
```

## Overview

Line layout includes word wrapping, hyphenation, and line breaking in either vertical or horizontal rectangles. A typesetter object takes as input an attributed string and produces a line of typeset glyphs (composed into glyph runs) in a [`CTLine`](ctline.md) object. The typesetter performs character-to-glyph encoding, glyph ordering, and positional operations, such as kerning, tracking, and baseline adjustments. If multiline layout is needed, it is performed by a [`CTFramesetter`](ctframesetter.md) object, which calls into the typesetter to generate the typeset lines to fill the frame.

A [`CTFramesetter`](ctframesetter.md) encapsulates a typesetter and provides a reference to it as a convenience, but a caller may also choose to create a freestanding typesetter.

## Topics

### Creating a Typesetter

- [`CTTypesetterCreateWithAttributedString(_:)`](cttypesettercreatewithattributedstring(__)~ec7996.md) — Creates an immutable typesetter object using an attributed string.
- [`CTTypesetterCreateWithAttributedStringAndOptions(_:_:)`](cttypesettercreatewithattributedstringandoptions(____)~35539d.md) — Creates an immutable typesetter object using an attributed string and a dictionary of options.

### Creating Lines

- [`CTTypesetterCreateLine(_:_:)`](cttypesettercreateline(____)~45b1c9.md) — Creates an immutable line from the typesetter.
- [`CTTypesetterCreateLineWithOffset(_:_:_:)`](cttypesettercreatelinewithoffset(______)~350a4e.md) — Creates an immutable line from the typesetter at a specified line offset.

### Breaking Lines

- [`CTTypesetterSuggestLineBreak(_:_:_:)`](cttypesettersuggestlinebreak(______)~03248c.md) — Suggests a contextual line breakpoint based on the width provided.
- [`CTTypesetterSuggestLineBreakWithOffset(_:_:_:_:)`](cttypesettersuggestlinebreakwithoffset(________)~1afb72.md) — Suggests a contextual line breakpoint based on the width provided and the specified offset.
- [`CTTypesetterSuggestClusterBreak(_:_:_:)`](cttypesettersuggestclusterbreak(______)~4e24f5.md) — Suggests a cluster line breakpoint based on the width provided.
- [`CTTypesetterSuggestClusterBreakWithOffset(_:_:_:_:)`](cttypesettersuggestclusterbreakwithoffset(________)~32ae81.md) — Suggests a cluster line breakpoint based on the specified width and line offset.

### Getting the Type Identifier

- [`CTTypesetterGetTypeID()`](cttypesettergettypeid().md) — Returns the Core Foundation type identifier of the typesetter object.

### Constants

- [Typesetter Options](typesetter-options.md) — Control aspects of the typesetter’s text processing.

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
- [`CTGlyphInfo`](ctglyphinfo.md) — Override a font’s specified mapping from Unicode to the glyph ID.
- [`CTLine`](ctline.md) — A line of text.
- [`CTParagraphStyle`](ctparagraphstyle.md) — Paragraph or ruler attributes in an attributed string.
- [`CTRun`](ctrun.md) — A glyph run.
- [`CTRunDelegate`](ctrundelegate.md) — A run delegate.
- [`CTTextTab`](cttexttab.md) — A tab in a paragraph style, storing an alignment type and location.
