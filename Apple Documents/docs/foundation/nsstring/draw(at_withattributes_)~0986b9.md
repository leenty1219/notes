---
title: "draw(at:withAttributes:)"
path: /documentation/foundation/nsstring/draw(at:withattributes:)
url: https://developer.apple.com/documentation/foundation/nsstring/draw(at:withattributes:)
kind: method
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# draw(at:withAttributes:)

*Instance Method*

Draws the receiver with the font and other display characteristics of the given attributes, at the specified point in the current graphics context.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func draw(at point: CGPoint, withAttributes attrs: [NSAttributedString.Key : Any]? = nil)
```

## Parameters

- `point`: The point in the current graphics context where you want to start drawing the string. The coordinate system of the graphics context is usually defined by the view in which you are drawing. In AppKit, the origin is normally in the lower-left corner of the drawing area, but the origin is in the upper-left corner if the focused view is flipped.
- `attrs`: A dictionary of text attributes to be applied to the string. These are the same attributes that can be applied to an [`NSAttributedString`](../nsattributedstring.md) object, but in the case of `NSString` objects, the attributes apply to the entire string, rather than ranges within the string.

## Discussion

The width (height for vertical layout) of the rendering area is unlimited, unlike [`draw(in:withAttributes:)`](draw(in_withattributes_)~1932ae.md), which uses a bounding rectangle. As a result, this method renders the text in a single line. However, if newline characters are present in the string, those characters are honored and cause subsequent text to be placed on the next line underneath the starting point.

There must be either a focused view or an active graphics context when you call this method.

## See Also

### Sizing and Drawing Strings

- [`draw(in:withAttributes:)`](draw(in_withattributes_)~1932ae.md) — Draws the attributed string inside the specified bounding rectangle.
- [`draw(with:options:attributes:context:)`](draw(with_options_attributes_context_)~2bab3c.md) — Draws the attributed string in the specified bounding rectangle using the provided options.
- [`boundingRect(with:options:attributes:context:)`](boundingrect(with_options_attributes_context_)~fc4c1d.md) — Calculates and returns the bounding rect for the receiver drawn using the given options and display characteristics, within the specified rectangle in the current graphics context.
- [`size(withAttributes:)`](size(withattributes_)~6b8fe8.md) — Returns the bounding box size the receiver occupies when drawn with the given attributes.
- [`variantFittingPresentationWidth(_:)`](variantfittingpresentationwidth(__)~97ad37.md) — Returns a string variation suitable for the specified presentation width.
- [`NSStringDrawingOptions`](../../uikit/nsstringdrawingoptions.md) — Constants that specify the rendering options for drawing a string.
