---
title: "url(at:effectiveRange:)"
path: /documentation/foundation/nsattributedstring/url(at:effectiverange:)
url: https://developer.apple.com/documentation/foundation/nsattributedstring/url(at:effectiverange:)
kind: method
module: Foundation
platforms: "macOS 10.5+ (deprecated 10.11)"
---

# url(at:effectiveRange:)

*Instance Method*

Returns a URL, either from a link attribute or from text at the specified location that appears to be a URL string, for use in automatic link detection.

**Availability:** macOS 10.5+ (deprecated 10.11)

```swift
func url(at location: Int, effectiveRange: NSRangePointer) -> URL?
```

## Parameters

- `location`: The character index in the string at which the method checks for a link.
- `effectiveRange`: The actual range covered by the link attribute or URL string, or of non-URL text if no apparent URL is found.

## Return Value

The URL found at `location`.

## See Also

### Deprecated Instance Methods

- [`draw(with:options:)`](draw(with_options_)~9f5e74.md) — Draws the attributed string with the specified options within the specified rectangle in the current graphics context. *(deprecated)*
- [`boundingRect(with:options:)`](boundingrect(with_options_)~afcb90.md) — Calculates and returns a bounding rectangle for the attributed string using the options specified within the specified rectangle in the current graphics context. *(deprecated)*
