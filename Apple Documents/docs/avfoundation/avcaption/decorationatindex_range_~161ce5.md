---
title: "decorationAtIndex:range:"
path: /documentation/avfoundation/avcaption/decorationatindex:range:
url: https://developer.apple.com/documentation/avfoundation/avcaption/decorationatindex:range:
kind: method
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS"
---

# decorationAtIndex:range:

*Instance Method*

Returns the text decoration at the index position.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS

```occ
- (AVCaptionDecoration) decorationAtIndex:(NSInteger) index range:(NSRange *) outRange;
```

## Parameters

- `index`: A character position in the caption text.
- `outRange`: A pointer to store the range to which the returned decoration applies.

## Return Value

The text decoration.

## See Also

### Accessing font styles

- [`fontStyleAtIndex:range:`](fontstyleatindex_range_~2d2c5f.md) — Returns the font style and range at the index position.
- [`AVCaption.FontStyle`](fontstyle.md) — Font styles for caption text.
- [`fontWeightAtIndex:range:`](fontweightatindex_range_~a9bf52.md) — Returns the font weight and range at the index position.
- [`AVCaption.FontWeight`](fontweight.md) — Font weights for a caption.
- [`AVCaption.Decoration`](decoration.md) — Text decorations for caption text.
