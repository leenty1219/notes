---
title: "size(withAttributes:)"
path: /documentation/foundation/nsstring/size(withattributes:)
url: https://developer.apple.com/documentation/foundation/nsstring/size(withattributes:)
kind: method
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# size(withAttributes:)

*Instance Method*

Returns the bounding box size the receiver occupies when drawn with the given attributes.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func size(withAttributes attrs: [NSAttributedString.Key : Any]? = nil) -> CGSize
```

## Parameters

- `attrs`: A dictionary of text attributes to be applied to the string. These are the same attributes that can be applied to an `NSAttributedString` object, but in the case of `NSString` objects, the attributes apply to the entire string, rather than ranges within the string.

## Return Value

The bounding box size the receiver occupies when drawn with the specified attributes.

## Discussion

This method returns fractional sizes; to use a returned size to size views, you must raise its value to the nearest higher integer using the [`ceil`](../../kernel/1557272-ceil.md) function.

## See Also

### Sizing and Drawing Strings

- [`draw(at:withAttributes:)`](draw(at_withattributes_)~0986b9.md) — Draws the receiver with the font and other display characteristics of the given attributes, at the specified point in the current graphics context.
- [`draw(in:withAttributes:)`](draw(in_withattributes_)~1932ae.md) — Draws the attributed string inside the specified bounding rectangle.
- [`draw(with:options:attributes:context:)`](draw(with_options_attributes_context_)~2bab3c.md) — Draws the attributed string in the specified bounding rectangle using the provided options.
- [`boundingRect(with:options:attributes:context:)`](boundingrect(with_options_attributes_context_)~fc4c1d.md) — Calculates and returns the bounding rect for the receiver drawn using the given options and display characteristics, within the specified rectangle in the current graphics context.
- [`variantFittingPresentationWidth(_:)`](variantfittingpresentationwidth(__)~97ad37.md) — Returns a string variation suitable for the specified presentation width.
- [`NSStringDrawingOptions`](../../uikit/nsstringdrawingoptions.md) — Constants that specify the rendering options for drawing a string.
