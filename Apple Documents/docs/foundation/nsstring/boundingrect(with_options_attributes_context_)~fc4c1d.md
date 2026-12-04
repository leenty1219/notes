---
title: "boundingRect(with:options:attributes:context:)"
path: /documentation/foundation/nsstring/boundingrect(with:options:attributes:context:)
url: https://developer.apple.com/documentation/foundation/nsstring/boundingrect(with:options:attributes:context:)
kind: method
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# boundingRect(with:options:attributes:context:)

*Instance Method*

Calculates and returns the bounding rect for the receiver drawn using the given options and display characteristics, within the specified rectangle in the current graphics context.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func boundingRect(with size: CGSize, options: NSStringDrawingOptions = [], attributes: [NSAttributedString.Key : Any]? = nil, context: NSStringDrawingContext?) -> CGRect
```
*Platforms: iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS*

```swift
func boundingRect(with size: CGSize, options: NSString.DrawingOptions = [], attributes: [NSAttributedString.Key : Any]? = nil, context: NSStringDrawingContext?) -> CGRect
```
*Platforms: macOS*

## Parameters

- `size`: The size of the rectangle to draw in.
- `options`: String drawing options.
- `attributes`: A dictionary of text attributes to be applied to the string. These are the same attributes that can be applied to an `NSAttributedString` object, but in the case of `NSString` objects, the attributes apply to the entire string, rather than ranges within the string.
- `context`: The string drawing context to use for the receiver, specifying minimum scale factor and tracking adjustments.

## Return Value

The bounding rect for the receiver drawn using the given options and display characteristics. The rect origin returned from this method is the first glyph origin.

## Discussion

To correctly draw and size multi-line text, pass [`usesLineFragmentOrigin`](../../uikit/nsstringdrawingoptions/useslinefragmentorigin.md) in the options parameter.

This method returns fractional sizes (in the `size` component of the returned [`CGRect`](../../corefoundation/cgrect.md)); to use a returned size to size views, you must raise its value to the nearest higher integer using the [`ceil`](../../kernel/1557272-ceil.md) function.

This method returns the actual bounds of the glyphs in the string. Some of the glyphs (spaces, for example) are allowed to overlap the layout constraints specified by the size passed in, so in some cases the width value of the size component of the returned [`CGRect`](../../corefoundation/cgrect.md) can exceed the width value of the `size` parameter.

## See Also

### Sizing and Drawing Strings

- [`draw(at:withAttributes:)`](draw(at_withattributes_)~0986b9.md) — Draws the receiver with the font and other display characteristics of the given attributes, at the specified point in the current graphics context.
- [`draw(in:withAttributes:)`](draw(in_withattributes_)~1932ae.md) — Draws the attributed string inside the specified bounding rectangle.
- [`draw(with:options:attributes:context:)`](draw(with_options_attributes_context_)~2bab3c.md) — Draws the attributed string in the specified bounding rectangle using the provided options.
- [`size(withAttributes:)`](size(withattributes_)~6b8fe8.md) — Returns the bounding box size the receiver occupies when drawn with the given attributes.
- [`variantFittingPresentationWidth(_:)`](variantfittingpresentationwidth(__)~97ad37.md) — Returns a string variation suitable for the specified presentation width.
- [`NSStringDrawingOptions`](../../uikit/nsstringdrawingoptions.md) — Constants that specify the rendering options for drawing a string.
