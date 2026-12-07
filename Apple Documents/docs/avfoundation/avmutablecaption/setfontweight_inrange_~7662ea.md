---
title: "setFontWeight:inRange:"
path: /documentation/avfoundation/avmutablecaption/setfontweight:inrange:
url: https://developer.apple.com/documentation/avfoundation/avmutablecaption/setfontweight:inrange:
kind: method
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS"
---

# setFontWeight:inRange:

*Instance Method*

Sets the font weight for a range of text.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS

```occ
- (void) setFontWeight:(AVCaptionFontWeight) fontWeight inRange:(NSRange) range;
```

## Parameters

- `fontWeight`: The font weight.
- `range`: The range to which this font weight applies.

## See Also

### Configuring font styles

- [`AVCaption.FontStyle`](../avcaption/fontstyle.md) — Font styles for caption text.
- [`setFontStyle:inRange:`](setfontstyle_inrange_~994f73.md) — Sets the font style for a range of text.
- [`removeFontStyleInRange:`](removefontstyleinrange_~68fda4.md) — Removes a font style from a range of text.
- [`AVCaption.FontWeight`](../avcaption/fontweight.md) — Font weights for a caption.
- [`removeFontWeightInRange:`](removefontweightinrange_~0945f4.md) — Removes a font weight from a range of text.
- [`AVCaption.Decoration`](../avcaption/decoration.md) — Text decorations for caption text.
- [`setDecoration:inRange:`](setdecoration_inrange_~0eb90a.md) — Sets a decoration for a range of text.
- [`removeDecorationInRange:`](removedecorationinrange_~8b2b5c.md) — Removes a decoration from a range of text.
