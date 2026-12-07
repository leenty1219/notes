---
title: "setDecoration(_:in:)"
path: /documentation/avfoundation/avmutablecaption/setdecoration(_:in:)
url: https://developer.apple.com/documentation/avfoundation/avmutablecaption/setdecoration(_:in:)
kind: method
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# setDecoration(_:in:)

*Instance Method*

Sets a decoration for a range of text.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
@nonobjc func setDecoration(_ decoration: AVCaption.Decoration, in range: NSRange)
```

## Parameters

- `decoration`: The decoration.
- `range`: The range to which this decoration applies.

## See Also

### Configuring font styles

- [`AVCaption.FontStyle`](../avcaption/fontstyle.md) — Font styles for caption text.
- [`setFontStyle(_:in:)`](setfontstyle(__in_)~3de9f2.md) — Sets the font style for a range of text.
- [`removeFontStyle(in:)`](removefontstyle(in_)~71129b.md) — Removes a font style from a range of text.
- [`AVCaption.FontWeight`](../avcaption/fontweight.md) — Font weights for a caption.
- [`setFontWeight(_:in:)`](setfontweight(__in_)~be2990.md) — Sets the font weight for a range of text.
- [`removeFontWeight(in:)`](removefontweight(in_)~6aec84.md) — Removes a font weight from a range of text.
- [`AVCaption.Decoration`](../avcaption/decoration.md) — Text decorations for caption text.
- [`removeDecoration(in:)`](removedecoration(in_)~b50082.md) — Removes a decoration from a range of text.
