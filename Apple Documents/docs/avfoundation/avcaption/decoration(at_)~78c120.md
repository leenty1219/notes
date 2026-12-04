---
title: "decoration(at:)"
path: /documentation/avfoundation/avcaption/decoration(at:)
url: https://developer.apple.com/documentation/avfoundation/avcaption/decoration(at:)
kind: method
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# decoration(at:)

*Instance Method*

Returns the text decoration at the index position.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
@nonobjc func decoration(at index: String.Index) -> (AVCaption.Decoration, Range<String.Index>)
```

## Parameters

- `index`: A character position in the caption text.

## Return Value

A tuple that contains the text decoration and range to which it applies.

## See Also

### Accessing font styles

- [`fontStyle(at:)`](fontstyle(at_)~e972e0.md) — Returns the font style and range at the index position.
- [`AVCaption.FontStyle`](fontstyle.md) — Font styles for caption text.
- [`fontWeight(at:)`](fontweight(at_)~7fd240.md) — Returns the font weight and range at the index position.
- [`AVCaption.FontWeight`](fontweight.md) — Font weights for a caption.
- [`AVCaption.Decoration`](decoration.md) — Text decorations for caption text.
