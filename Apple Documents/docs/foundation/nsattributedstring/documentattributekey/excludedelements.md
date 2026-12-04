---
title: "excludedElements"
path: /documentation/foundation/nsattributedstring/documentattributekey/excludedelements
url: https://developer.apple.com/documentation/foundation/nsattributedstring/documentattributekey/excludedelements
kind: property
module: Foundation
platforms: "macOS 10.0+"
---

# excludedElements

*Type Property*

The HTML elements to exclude in generated HTML.

**Availability:** macOS 10.0+

```swift
static let excludedElements: NSAttributedString.DocumentAttributeKey
```

## Discussion

An [`NSArray`](../../nsarray.md) object containing [`NSString`](../../nsstring.md) objects, representing HTML elements not to be used in generated HTML.

## See Also

### Getting document appearance keys

- [`appearance`](appearance.md) — The appearance of the document.
- [`backgroundColor`](backgroundcolor.md) — The background color of the document.
- [`bottomMargin`](bottommargin.md) — The bottom margin of the document.
- [`defaultFontExcluded`](defaultfontexcluded.md)
- [`defaultTabInterval`](defaulttabinterval.md) — The default tab stop interval for the document.
- [`hyphenationFactor`](hyphenationfactor.md) — The hyphenation factor of the document.
- [`leftMargin`](leftmargin.md) — The left margin of the document.
- [`paperMargin`](papermargin.md) — The paper margin of the document.
- [`paperSize`](papersize.md) — The paper size for the document.
- [`prefixSpaces`](prefixspaces.md) — The number of spaces for indenting nested HTML elements.
- [`rightMargin`](rightmargin.md) — The right margin of the document.
- [`textLayoutSections`](textlayoutsections.md) — The layout orientations for each section.
- [`topMargin`](topmargin.md) — The top margin of the document.
- [`viewMode`](viewmode.md) — The view mode.
- [`viewSize`](viewsize.md) — The view size.
