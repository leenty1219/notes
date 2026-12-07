---
title: "draw(at:)"
path: /documentation/foundation/nsattributedstring/draw(at:)
url: https://developer.apple.com/documentation/foundation/nsattributedstring/draw(at:)
kind: method
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# draw(at:)

*Instance Method*

Draws the attributed string starting at the specified point in the current graphics context.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func draw(at point: CGPoint)
```

## Parameters

- `point`: The point in the current graphics context where you want to start drawing the string. The coordinate system of the graphics context is usually defined by the view in which you are drawing.

## Discussion

This method draws the entire string starting at the specified point. This method draws the line using the attributes specified in the attributed string itself. If newline characters are present in the string, those characters are honored and cause subsequent text to be placed on the next line underneath the starting point.

There must be either a focused view or an active graphics context when you call this method.

## See Also

### Related Documentation

- [`size()`](size().md) — Returns the size necessary to draw the string.
- [`lockFocus()`](../../appkit/nsview/lockfocus().md) — Locks the focus on the view, so subsequent commands take effect in the view’s window and coordinate system. *(deprecated)*

### Drawing the attributed string

- [`draw(in:)`](draw(in_)~4cf482.md) — Draws the attributed string inside the specified bounding rectangle in the current graphics context.
- [`draw(with:options:context:)`](draw(with_options_context_)~8d2237.md) — Draws the attributed string in the specified bounding rectangle using the provided options.
