---
title: "kCMTextMarkupAlignmentType_Left"
path: /documentation/coremedia/kcmtextmarkupalignmenttype_left
url: https://developer.apple.com/documentation/coremedia/kcmtextmarkupalignmenttype_left
kind: var
module: Core Media
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# kCMTextMarkupAlignmentType_Left

*Global Variable*

An alignment type that visually aligns text from left-to-right.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
let kCMTextMarkupAlignmentType_Left: CFString
```

## Discussion

For horizontally written text, the text alignment is always visually left-aligned (the system uniformly treats left-to-right and right-to-left). For vertical text, [`kCMTextMarkupAlignmentType_Left`](kcmtextmarkupalignmenttype_left.md) is equivalent to [`kCMTextMarkupAlignmentType_Start`](kcmtextmarkupalignmenttype_start.md).

## See Also

### Alignment Types

- [`kCMTextMarkupAlignmentType_Start`](kcmtextmarkupalignmenttype_start.md) — An alignment type that visually aligns the text at its starting side.
- [`kCMTextMarkupAlignmentType_Middle`](kcmtextmarkupalignmenttype_middle.md) — An alignment type that visually aligns text in the center between its starting and ending sides.
- [`kCMTextMarkupAlignmentType_End`](kcmtextmarkupalignmenttype_end.md) — An alignment type that visually aligns the text at its ending side.
- [`kCMTextMarkupAlignmentType_Right`](kcmtextmarkupalignmenttype_right.md) — An alignment type that visually aligns text from right-to-left.
