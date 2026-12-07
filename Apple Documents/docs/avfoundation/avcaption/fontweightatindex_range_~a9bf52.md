---
title: "fontWeightAtIndex:range:"
path: /documentation/avfoundation/avcaption/fontweightatindex:range:
url: https://developer.apple.com/documentation/avfoundation/avcaption/fontweightatindex:range:
kind: method
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS"
---

# fontWeightAtIndex:range:

*Instance Method*

Returns the font weight and range at the index position.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS

```occ
- (AVCaptionFontWeight) fontWeightAtIndex:(NSInteger) index range:(NSRange *) outRange;
```

## Parameters

- `index`: A character position in the caption text.
- `outRange`: A pointer that stores the range to which the returned weight applies.

## Return Value

The font weight.

## See Also

### Accessing font styles

- [`fontStyleAtIndex:range:`](fontstyleatindex_range_~2d2c5f.md) — Returns the font style and range at the index position.
- [`AVCaption.FontStyle`](fontstyle.md) — Font styles for caption text.
- [`AVCaption.FontWeight`](fontweight.md) — Font weights for a caption.
- [`decorationAtIndex:range:`](decorationatindex_range_~161ce5.md) — Returns the text decoration at the index position.
- [`AVCaption.Decoration`](decoration.md) — Text decorations for caption text.
