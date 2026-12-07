---
title: "setFontStyle:inRange:"
path: /documentation/avfoundation/avmutablecaption/setfontstyle:inrange:
url: https://developer.apple.com/documentation/avfoundation/avmutablecaption/setfontstyle:inrange:
kind: method
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS"
---

# setFontStyle:inRange:

*Instance Method*

Sets the font style for a range of text.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS

```occ
- (void) setFontStyle:(AVCaptionFontStyle) fontStyle inRange:(NSRange) range;
```

## Parameters

- `fontStyle`: The font style.
- `range`: The range to which this style applies.

## See Also

### Configuring font styles

- [`AVCaption.FontStyle`](../avcaption/fontstyle.md) — Font styles for caption text.
- [`removeFontStyleInRange:`](removefontstyleinrange_~68fda4.md) — Removes a font style from a range of text.
- [`AVCaption.FontWeight`](../avcaption/fontweight.md) — Font weights for a caption.
- [`setFontWeight:inRange:`](setfontweight_inrange_~7662ea.md) — Sets the font weight for a range of text.
- [`removeFontWeightInRange:`](removefontweightinrange_~0945f4.md) — Removes a font weight from a range of text.
- [`AVCaption.Decoration`](../avcaption/decoration.md) — Text decorations for caption text.
- [`setDecoration:inRange:`](setdecoration_inrange_~0eb90a.md) — Sets a decoration for a range of text.
- [`removeDecorationInRange:`](removedecorationinrange_~8b2b5c.md) — Removes a decoration from a range of text.
