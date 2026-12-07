---
title: "foregroundColor"
path: /documentation/foundation/nsattributedstring/key/foregroundcolor
url: https://developer.apple.com/documentation/foundation/nsattributedstring/key/foregroundcolor
kind: property
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# foregroundColor

*Type Property*

The color of the text.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static let foregroundColor: NSAttributedString.Key
```

## Discussion

In macOS, the value of this attribute is an [`NSColor`](../../../appkit/nscolor.md) instance. In iOS, tvOS, watchOS, and Mac Catalyst, the value of this attribute is a [`UIColor`](../../../uikit/uicolor.md) instance. Use this attribute to specify the color of the text during rendering. If you don’t specify this attribute, the text renders in black.

## See Also

### Getting rendering attribute keys

- [`backgroundColor`](backgroundcolor.md) — The color of the background behind the text.
- [`baselineOffset`](baselineoffset.md) — The vertical offset for the position of the text.
- [`font`](font.md) — The font of the text.
- [`glyphInfo`](glyphinfo.md) — The name of a glyph info object.
- [`kern`](kern.md) — The kerning of the text.
- [`ligature`](ligature.md) — The ligature of the text.
- [`paragraphStyle`](paragraphstyle.md) — The paragraph style of the text.
- [`strikethroughColor`](strikethroughcolor.md) — The color of the strikethrough.
- [`strikethroughStyle`](strikethroughstyle.md) — The strikethrough style of the text.
- [`strokeColor`](strokecolor.md) — The color of the stroke.
- [`strokeWidth`](strokewidth.md) — The width of the stroke.
- [`superscript`](superscript.md) — The superscript of the text.
- [`tracking`](tracking.md) — The amount to modify the default tracking.
- [`underlineColor`](underlinecolor.md) — The color of the underline.
- [`underlineStyle`](underlinestyle.md) — The underline style of the text.
