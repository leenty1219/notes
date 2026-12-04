---
title: "boundingRect(with:options:)"
path: /documentation/foundation/nsattributedstring/boundingrect(with:options:)
url: https://developer.apple.com/documentation/foundation/nsattributedstring/boundingrect(with:options:)
kind: method
module: Foundation
platforms: "macOS 10.0+ (deprecated 27.2)"
---

# boundingRect(with:options:)

*Instance Method*

Calculates and returns a bounding rectangle for the attributed string using the options specified within the specified rectangle in the current graphics context.

**Availability:** macOS 10.0+ (deprecated 27.2)

```swift
func boundingRect(with size: NSSize, options: NSString.DrawingOptions = []) -> NSRect
```

## Parameters

- `size`: The size of the rectangle to draw in.
- `options`: The string drawing options. See [`NSStringDrawingOptions`](../../uikit/nsstringdrawingoptions.md) for the possible values.

## Return Value

The bounding rectangle in the current graphics context.

## Discussion

The origin of the rectangle returned from this method is the first glyph origin.

## See Also

### Deprecated Instance Methods

- [`url(at:effectiveRange:)`](url(at_effectiverange_)~116f94.md) — Returns a URL, either from a link attribute or from text at the specified location that appears to be a URL string, for use in automatic link detection. *(deprecated)*
- [`draw(with:options:)`](draw(with_options_)~9f5e74.md) — Draws the attributed string with the specified options within the specified rectangle in the current graphics context. *(deprecated)*
