---
title: "kCMTextMarkupAttribute_OrthogonalLinePositionPercentageRelativeToWritingDirection"
path: /documentation/coremedia/kcmtextmarkupattribute_orthogonallinepositionpercentagerelativetowritingdirection
url: https://developer.apple.com/documentation/coremedia/kcmtextmarkupattribute_orthogonallinepositionpercentagerelativetowritingdirection
kind: var
module: Core Media
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# kCMTextMarkupAttribute_OrthogonalLinePositionPercentageRelativeToWritingDirection

*Global Variable*

The placement of the first line in a block of text as a percentage in the direction orthogonal to the writing direction.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
let kCMTextMarkupAttribute_OrthogonalLinePositionPercentageRelativeToWritingDirection: CFString
```

## Discussion

This attribute’s value must be a non-negative `CFNumber` that expresses the position of the center of the cue relative to the writing direction. The line position is orthogonal (or perpendicular) to the writing direction — that is, for a horizontal writing direction it’s vertical, and for a vertical writing direction, it’s horizontal. This attribute expresses the line position as a percentage of the dimensions of the video frame in the relevant direction. For example, 0 percent is the top of the video frame and 100 percent is the bottom of the video frame for horizontal writing layout.

If you use this attribute, apply it to the entire attributed string.

## See Also

### Layout

- [`kCMTextMarkupAttribute_VerticalLayout`](kcmtextmarkupattribute_verticallayout.md) — The vertical layout of a text block.
- [`kCMTextMarkupAttribute_Alignment`](kcmtextmarkupattribute_alignment.md) — The text alignment in the writing direction of the first line of text.
- [`kCMTextMarkupAttribute_TextPositionPercentageRelativeToWritingDirection`](kcmtextmarkupattribute_textpositionpercentagerelativetowritingdirection.md) — The placement of the block of text as a percentage in the writing direction.
- [`kCMTextMarkupAttribute_WritingDirectionSizePercentage`](kcmtextmarkupattribute_writingdirectionsizepercentage.md) — The width or height as a percentage of the bounding box that contains the text.
