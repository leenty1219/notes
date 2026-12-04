---
title: "kCMTextMarkupAttribute_WritingDirectionSizePercentage"
path: /documentation/coremedia/kcmtextmarkupattribute_writingdirectionsizepercentage
url: https://developer.apple.com/documentation/coremedia/kcmtextmarkupattribute_writingdirectionsizepercentage
kind: var
module: Core Media
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# kCMTextMarkupAttribute_WritingDirectionSizePercentage

*Global Variable*

The width or height as a percentage of the bounding box that contains the text.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
let kCMTextMarkupAttribute_WritingDirectionSizePercentage: CFString
```

## Discussion

This attribute’s value must be a non-negative `CFNumber` that expresses the width of the bounding box for text layout as a percentage of the video frame’s dimension in the writing direction. For a horizontal writing direction, it’s the width. For a vertical writing direction, it’s the height.

If you use this attribute, apply it to the entire attributed string.

## See Also

### Layout

- [`kCMTextMarkupAttribute_VerticalLayout`](kcmtextmarkupattribute_verticallayout.md) — The vertical layout of a text block.
- [`kCMTextMarkupAttribute_Alignment`](kcmtextmarkupattribute_alignment.md) — The text alignment in the writing direction of the first line of text.
- [`kCMTextMarkupAttribute_TextPositionPercentageRelativeToWritingDirection`](kcmtextmarkupattribute_textpositionpercentagerelativetowritingdirection.md) — The placement of the block of text as a percentage in the writing direction.
- [`kCMTextMarkupAttribute_OrthogonalLinePositionPercentageRelativeToWritingDirection`](kcmtextmarkupattribute_orthogonallinepositionpercentagerelativetowritingdirection.md) — The placement of the first line in a block of text as a percentage in the direction orthogonal to the writing direction.
