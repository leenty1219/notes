---
title: "size()"
path: /documentation/foundation/nsattributedstring/size()
url: https://developer.apple.com/documentation/foundation/nsattributedstring/size()
kind: method
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# size()

*Instance Method*

Returns the size necessary to draw the string.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func size() -> CGSize
```

## Return Value

The minimum size required to draw the entire contents of the string.

## Discussion

You can use this method prior to drawing to compute how much space is required to draw the string.

This method may return fractional sizes. When setting the size of your view, use the [`ceil`](../../kernel/1557272-ceil.md) function to round fractional values up to the nearest whole number.

## See Also

### Related Documentation

- [`draw(at:)`](draw(at_)~42740d.md) — Draws the attributed string starting at the specified point in the current graphics context.
- [`draw(in:)`](draw(in_)~4cf482.md) — Draws the attributed string inside the specified bounding rectangle in the current graphics context.

### Getting metrics for the string

- [`boundingRect(with:options:context:)`](boundingrect(with_options_context_)~539ed2.md) — Returns the bounding rectangle necessary to draw the string.
- [`containsAttachments(in:)`](containsattachments(in_)~f2c1ab.md) — Returns a Boolean value that indicates if the attributed string contains an attachment in the specified range.
