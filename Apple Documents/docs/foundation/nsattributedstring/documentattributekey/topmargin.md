---
title: "topMargin"
path: /documentation/foundation/nsattributedstring/documentattributekey/topmargin
url: https://developer.apple.com/documentation/foundation/nsattributedstring/documentattributekey/topmargin
kind: property
module: Foundation
platforms: "macOS 10.0+"
---

# topMargin

*Type Property*

The top margin of the document.

**Availability:** macOS 10.0+

```swift
static let topMargin: NSAttributedString.DocumentAttributeKey
```

## Discussion

The value of this attribute is an [`NSNumber`](../../nsnumber.md) object containing a float, in points.

The string constant in macOS 10.3 and earlier is `@"TopMargin"`.

## See Also

### Getting document appearance keys

- [`appearance`](appearance.md) — The appearance of the document.
- [`backgroundColor`](backgroundcolor.md) — The background color of the document.
- [`bottomMargin`](bottommargin.md) — The bottom margin of the document.
- [`defaultFontExcluded`](defaultfontexcluded.md)
- [`defaultTabInterval`](defaulttabinterval.md) — The default tab stop interval for the document.
- [`excludedElements`](excludedelements.md) — The HTML elements to exclude in generated HTML.
- [`hyphenationFactor`](hyphenationfactor.md) — The hyphenation factor of the document.
- [`leftMargin`](leftmargin.md) — The left margin of the document.
- [`paperMargin`](papermargin.md) — The paper margin of the document.
- [`paperSize`](papersize.md) — The paper size for the document.
- [`prefixSpaces`](prefixspaces.md) — The number of spaces for indenting nested HTML elements.
- [`rightMargin`](rightmargin.md) — The right margin of the document.
- [`textLayoutSections`](textlayoutsections.md) — The layout orientations for each section.
- [`viewMode`](viewmode.md) — The view mode.
- [`viewSize`](viewsize.md) — The view size.
