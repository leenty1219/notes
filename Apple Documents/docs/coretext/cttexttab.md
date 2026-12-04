---
title: "CTTextTab"
path: /documentation/coretext/cttexttab
url: https://developer.apple.com/documentation/coretext/cttexttab
kind: class
module: Core Text
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CTTextTab

*Class*

A tab in a paragraph style, storing an alignment type and location.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
class CTTextTab
```

## Overview

Core Text supports five alignment types: [`CTTextAlignment.left`](cttextalignment/left.md), [`CTTextAlignment.center`](cttextalignment/center.md), [`CTTextAlignment.right`](cttextalignment/right.md), [`CTTextAlignment.justified`](cttextalignment/justified.md) and [`CTTextAlignment.natural`](cttextalignment/natural.md). These alignment types are absolute, not based on the line sweep direction of text.

For example, tabbed text is always positioned to the left of a right-aligned tab, whether the line sweep direction is left to right or right to left. A tab’s location, on the other hand, is relative to the back margin. A tab set at 1.5 inches, for example, is at 1.5 inches from the right in right-to-left text.

## Topics

### Creating Text Tabs

- [`CTTextTabCreate(_:_:_:)`](cttexttabcreate(______)~bc4e79.md) — Creates and initializes a new text tab object.
- [`kCTTabColumnTerminatorsAttributeName`](kcttabcolumnterminatorsattributename.md) — Specifies the terminating character for a tab column.

### Getting Text Tab Data

- [`CTTextTabGetAlignment(_:)`](cttexttabgetalignment(__)~da2f78.md) — Returns the text alignment of the tab.
- [`CTTextTabGetLocation(_:)`](cttexttabgetlocation(__)~e70071.md) — Returns the tab’s ruler location.
- [`CTTextTabGetOptions(_:)`](cttexttabgetoptions(__)~6e3b4b.md) — Returns the dictionary of attributes associated with the tab.

### Getting the Type Identifier

- [`CTTextTabGetTypeID()`](cttexttabgettypeid().md) — Returns the Core Foundation type identifier of the text tab object.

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
- [`CTTypesetter`](cttypesetter.md) — A typesetter which performs line layout.
