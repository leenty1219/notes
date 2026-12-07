---
title: "fontStyleAtIndex:range:"
path: /documentation/avfoundation/avcaption/fontstyleatindex:range:
url: https://developer.apple.com/documentation/avfoundation/avcaption/fontstyleatindex:range:
kind: method
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS"
---

# fontStyleAtIndex:range:

*Instance Method*

Returns the font style and range at the index position.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS

```occ
- (AVCaptionFontStyle) fontStyleAtIndex:(NSInteger) index range:(NSRange *) outRange;
```

## Parameters

- `index`: A character position in the caption text.
- `outRange`: A pointer that stores the range to which the returned style applies.

## Return Value

The font style.

## See Also

### Accessing font styles

- [`AVCaption.FontStyle`](fontstyle.md) — Font styles for caption text.
- [`fontWeightAtIndex:range:`](fontweightatindex_range_~a9bf52.md) — Returns the font weight and range at the index position.
- [`AVCaption.FontWeight`](fontweight.md) — Font weights for a caption.
- [`decorationAtIndex:range:`](decorationatindex_range_~161ce5.md) — Returns the text decoration at the index position.
- [`AVCaption.Decoration`](decoration.md) — Text decorations for caption text.
