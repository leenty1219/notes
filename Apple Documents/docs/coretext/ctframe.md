---
title: "CTFrame"
path: /documentation/coretext/ctframe
url: https://developer.apple.com/documentation/coretext/ctframe
kind: class
module: Core Text
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CTFrame

*Class*

A frame.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
class CTFrame
```

## Overview

A frame contains multiple lines of text. The frame object is the output resulting from the text-framing process performed by a [`CTFramesetter`](ctframesetter.md) object.

You can draw the entire text frame directly into the current graphic context. The frame object contains an array of line objects that can be retrieved for individual rendering or to get glyph information.

## Topics

### Getting Frame Data

- [`CTFrameGetStringRange(_:)`](ctframegetstringrange(__)~0b38b3.md) — Returns the range of characters originally requested to fill the frame.
- [`CTFrameGetVisibleStringRange(_:)`](ctframegetvisiblestringrange(__)~90f1e9.md) — Returns the range of characters that actually fit in the frame.
- [`CTFrameGetPath(_:)`](ctframegetpath(__)~a6bc6d.md) — Returns the path used to create the frame.
- [`CTFrameGetFrameAttributes(_:)`](ctframegetframeattributes(__)~57d2d5.md) — Returns the frame attributes used to create the frame.

### Getting Lines

- [`CTFrameGetLines(_:)`](ctframegetlines(__)~d631d4.md) — Returns an array of lines stored in the frame.
- [`CTFrameGetLineOrigins(_:_:_:)`](ctframegetlineorigins(______)~a05219.md) — Copies a range of line origins for a frame.

### Drawing the Frame

- [`CTFrameDraw(_:_:)`](ctframedraw(____)~e6199e.md) — Draws an entire frame into a context.

### Getting the Type Identifier

- [`CTFrameGetTypeID()`](ctframegettypeid().md) — Returns the type identifier for the CTFrame opaque type.

### Data Types

- [`CTFramePathFillRule`](ctframepathfillrule.md) — These constants specify the fill rule used by a frame

### Constants

- [`CTFrameProgression`](ctframeprogression.md) — Constants that specify frame progression types.
- [`kCTFrameProgressionAttributeName`](kctframeprogressionattributename.md) — Specifies progression for a frame.
- [`kCTFramePathFillRuleAttributeName`](kctframepathfillruleattributename.md) — The key used to specify the fill rule for a frame.
- [`kCTFramePathWidthAttributeName`](kctframepathwidthattributename.md) — The key used to specify the frame width.
- [`kCTFrameClippingPathsAttributeName`](kctframeclippingpathsattributename.md) — Specifies array of paths to clip frame.
- [`kCTFramePathClippingPathAttributeName`](kctframepathclippingpathattributename.md) — Specifies clipping path.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.

## See Also

### Opaque Types

- [`CTFont`](ctfont.md) — A font object.
- [`CTFontCollection`](ctfontcollection.md) — A font collection.
- [`CTFontDescriptor`](ctfontdescriptor.md) — A font descriptor.
- [`CTFramesetter`](ctframesetter.md) — Generate text frames.
- [`CTGlyphInfo`](ctglyphinfo.md) — Override a font’s specified mapping from Unicode to the glyph ID.
- [`CTLine`](ctline.md) — A line of text.
- [`CTParagraphStyle`](ctparagraphstyle.md) — Paragraph or ruler attributes in an attributed string.
- [`CTRun`](ctrun.md) — A glyph run.
- [`CTRunDelegate`](ctrundelegate.md) — A run delegate.
- [`CTTextTab`](cttexttab.md) — A tab in a paragraph style, storing an alignment type and location.
- [`CTTypesetter`](cttypesetter.md) — A typesetter which performs line layout.
