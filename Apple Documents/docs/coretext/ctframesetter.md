---
title: "CTFramesetter"
path: /documentation/coretext/ctframesetter
url: https://developer.apple.com/documentation/coretext/ctframesetter
kind: class
module: Core Text
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CTFramesetter

*Class*

Generate text frames.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
class CTFramesetter
```

## Overview

`CTFramesetter` is an object factory for [`CTFrame`](ctframe.md) objects.

The framesetter takes an attributed string object and a shape descriptor object and calls into the typesetter to create line objects that fill that shape. The output is a frame object containing an array of lines. The frame can then draw itself directly into the current graphic context.

## Topics

### Creating a Framesetter

- [`CTFramesetterCreateWithAttributedString(_:)`](ctframesettercreatewithattributedstring(__)~ca7c33.md) — Creates an immutable framesetter object from an attributed string.
- [`CTFramesetterCreateWithTypesetter(_:)`](ctframesettercreatewithtypesetter(__)~a3920b.md) — Creates a framesetter directly from a typesetter.

### Creating Frames

- [`CTFramesetterCreateFrame(_:_:_:_:)`](ctframesettercreateframe(________)~2835be.md) — Creates an immutable frame using a framesetter.
- [`CTFramesetterGetTypesetter(_:)`](ctframesettergettypesetter(__)~f454a3.md) — Returns the typesetter object being used by the framesetter.

### Frame Sizing

- [`CTFramesetterSuggestFrameSizeWithConstraints(_:_:_:_:_:)`](ctframesettersuggestframesizewithconstraints(__________)~1e8108.md) — Determines the frame size needed for a string range.

### Getting the Type Identifier

- [`CTFramesetterGetTypeID()`](ctframesettergettypeid().md) — Returns the Core Foundation type identifier of the framesetter object.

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
- [`CTGlyphInfo`](ctglyphinfo.md) — Override a font’s specified mapping from Unicode to the glyph ID.
- [`CTLine`](ctline.md) — A line of text.
- [`CTParagraphStyle`](ctparagraphstyle.md) — Paragraph or ruler attributes in an attributed string.
- [`CTRun`](ctrun.md) — A glyph run.
- [`CTRunDelegate`](ctrundelegate.md) — A run delegate.
- [`CTTextTab`](cttexttab.md) — A tab in a paragraph style, storing an alignment type and location.
- [`CTTypesetter`](cttypesetter.md) — A typesetter which performs line layout.
