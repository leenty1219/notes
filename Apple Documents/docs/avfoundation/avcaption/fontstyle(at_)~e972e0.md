---
title: "fontStyle(at:)"
path: /documentation/avfoundation/avcaption/fontstyle(at:)
url: https://developer.apple.com/documentation/avfoundation/avcaption/fontstyle(at:)
kind: method
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# fontStyle(at:)

*Instance Method*

Returns the font style and range at the index position.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
@nonobjc func fontStyle(at index: String.Index) -> (AVCaption.FontStyle, Range<String.Index>)
```

## Parameters

- `index`: A character position in the caption text.

## Return Value

A tuple that contains the font style and range to which it applies.

## See Also

### Accessing font styles

- [`AVCaption.FontStyle`](fontstyle.md) — Font styles for caption text.
- [`fontWeight(at:)`](fontweight(at_)~7fd240.md) — Returns the font weight and range at the index position.
- [`AVCaption.FontWeight`](fontweight.md) — Font weights for a caption.
- [`decoration(at:)`](decoration(at_)~78c120.md) — Returns the text decoration at the index position.
- [`AVCaption.Decoration`](decoration.md) — Text decorations for caption text.
