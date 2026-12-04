---
title: "CTParagraphStyle"
path: /documentation/coretext/ctparagraphstyle
url: https://developer.apple.com/documentation/coretext/ctparagraphstyle
kind: class
module: Core Text
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CTParagraphStyle

*Class*

Paragraph or ruler attributes in an attributed string.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
class CTParagraphStyle
```

## Overview

A paragraph style object represents a complex attribute value in an attributed string, storing a number of subattributes that affect paragraph layout for the characters of the string. Among these subattributes are alignment, tab stops, writing direction, line-breaking mode, and indentation settings.

## Topics

### Creating Paragraph Styles

- [`CTParagraphStyleCreate(_:_:)`](ctparagraphstylecreate(____)~d4051e.md) — Creates an immutable paragraph style.
- [`CTParagraphStyleCreateCopy(_:)`](ctparagraphstylecreatecopy(__)~2d1880.md) — Creates an immutable copy of a paragraph style.

### Getting the Value of a Style Specifier

- [`CTParagraphStyleGetValueForSpecifier(_:_:_:_:)`](ctparagraphstylegetvalueforspecifier(________)~4d1808.md) — Obtains the current value for a single setting specifier.

### Getting the Type Identifier

- [`CTParagraphStyleGetTypeID()`](ctparagraphstylegettypeid().md) — Returns the Core Foundation type identifier of the paragraph style object.

### Data Types

- [`CTParagraphStyleSetting`](ctparagraphstylesetting.md) — This structure is used to alter the paragraph style.

### Constants

- [`CTTextAlignment`](cttextalignment.md) — Constants that specify text alignment.
- [`CTLineBreakMode`](ctlinebreakmode.md) — These constants specify what happens when a line is too long for its frame.
- [`CTWritingDirection`](ctwritingdirection.md) — These constants specify the writing direction.
- [`CTParagraphStyleSpecifier`](ctparagraphstylespecifier.md) — Constants used to query and modify a paragraph style object.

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
- [`CTRun`](ctrun.md) — A glyph run.
- [`CTRunDelegate`](ctrundelegate.md) — A run delegate.
- [`CTTextTab`](cttexttab.md) — A tab in a paragraph style, storing an alignment type and location.
- [`CTTypesetter`](cttypesetter.md) — A typesetter which performs line layout.
