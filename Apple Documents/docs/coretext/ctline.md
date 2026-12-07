---
title: "CTLine"
path: /documentation/coretext/ctline
url: https://developer.apple.com/documentation/coretext/ctline
kind: class
module: Core Text
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CTLine

*Class*

A line of text.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
class CTLine
```

## Overview

A `CTLine` object contains an array of glyph runs. Line objects are created by the typesetter during a framesetting operation and can draw themselves directly into a graphics context.

## Topics

### Creating Lines

- [`CTLineCreateWithAttributedString(_:)`](ctlinecreatewithattributedstring(__)~08fde9.md) — Creates a single immutable line object from an attributed string.
- [`CTLineCreateTruncatedLine(_:_:_:_:)`](ctlinecreatetruncatedline(________)~9bac1a.md) — Creates a truncated line from an existing line.
- [`CTLineCreateJustifiedLine(_:_:_:)`](ctlinecreatejustifiedline(______)~de8f4c.md) — Creates a justified line from an existing line.

### Drawing the Line

- [`CTLineDraw(_:_:)`](ctlinedraw(____)~795d8c.md) — Draws a complete line.

### Getting Line Data

- [`CTLineGetGlyphCount(_:)`](ctlinegetglyphcount(__)~cd198a.md) — Returns the total glyph count for the line object.
- [`CTLineGetGlyphRuns(_:)`](ctlinegetglyphruns(__)~f289bc.md) — Returns the array of glyph runs that make up the line object.
- [`CTLineGetStringRange(_:)`](ctlinegetstringrange(__)~98616a.md) — Gets the range of characters that originally spawned the glyphs in the line.
- [`CTLineGetPenOffsetForFlush(_:_:_:)`](ctlinegetpenoffsetforflush(______)~704f4d.md) — Gets the pen offset required to draw flush text.

### Measuring Lines

- [`CTLineGetImageBounds(_:_:)`](ctlinegetimagebounds(____)~950a40.md) — Calculates the image bounds for a line.
- [`CTLineGetTypographicBounds(_:_:_:_:)`](ctlinegettypographicbounds(________)~4316db.md) — Calculates the typographic bounds of a line.
- [`CTLineGetTrailingWhitespaceWidth(_:)`](ctlinegettrailingwhitespacewidth(__)~2719f3.md) — Returns the trailing whitespace width for a line.

### Getting Line Positioning

- [`CTLineGetStringIndexForPosition(_:_:)`](ctlinegetstringindexforposition(____)~307921.md) — Performs hit testing.
- [`CTLineGetOffsetForStringIndex(_:_:_:)`](ctlinegetoffsetforstringindex(______)~eaf36a.md) — Determines the graphical offset or offsets for a string index.
- [`CTLineEnumerateCaretOffsets(_:_:)`](ctlineenumeratecaretoffsets(____)~b78a95.md) — Enumerates caret offsets for characters in a line.

### Getting the Type Identifier

- [`CTLineGetTypeID()`](ctlinegettypeid().md) — Returns the Core Foundation type identifier of the line object.

### Constants

- [`CTLineTruncationType`](ctlinetruncationtype.md) — Truncation types required by the [`CTLineCreateTruncatedLine(_:_:_:_:)`](ctlinecreatetruncatedline(________)~9bac1a.md) function to tell the truncation engine which type of truncation is being requested.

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
- [`CTParagraphStyle`](ctparagraphstyle.md) — Paragraph or ruler attributes in an attributed string.
- [`CTRun`](ctrun.md) — A glyph run.
- [`CTRunDelegate`](ctrundelegate.md) — A run delegate.
- [`CTTextTab`](cttexttab.md) — A tab in a paragraph style, storing an alignment type and location.
- [`CTTypesetter`](cttypesetter.md) — A typesetter which performs line layout.
