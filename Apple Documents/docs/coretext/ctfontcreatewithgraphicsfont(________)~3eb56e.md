---
title: "CTFontCreateWithGraphicsFont(_:_:_:_:)"
path: /documentation/coretext/ctfontcreatewithgraphicsfont(_:_:_:_:)
url: https://developer.apple.com/documentation/coretext/ctfontcreatewithgraphicsfont(_:_:_:_:)
kind: func
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTFontCreateWithGraphicsFont(_:_:_:_:)

*Function*

Creates a new font reference from an existing Core Graphics font reference.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTFontCreateWithGraphicsFont(_ graphicsFont: CGFont, _ size: CGFloat, _ matrix: UnsafePointer<CGAffineTransform>?, _ attributes: CTFontDescriptor?) -> CTFont
```

## Parameters

- `graphicsFont`: A valid Core Graphics font reference.
- `size`: The point size for the font reference. If `0.0` is specified the default font size of 12.0 is used.
- `matrix`: The transformation matrix for the font.  In most cases, set this parameter to be `NULL`.  If `NULL`, the identity matrix is used. Optional.
- `attributes`: Additional attributes that should be matched. Optional.

## Return Value

A new font reference for an existing [`CGFont`](../coregraphics/cgfont.md) object with the specified size, matrix, and additional attributes.

## See Also

### Converting Fonts

- [`CTFontCopyGraphicsFont(_:_:)`](ctfontcopygraphicsfont(____)~883439.md) — Returns a Core Graphics font reference and attributes.
- [`CTFontGetPlatformFont(_:_:)`](ctfontgetplatformfont(____)~cb0ca3.md) — Returns an ATS font reference and attributes. *(deprecated)*
- [`CTFontCreateWithPlatformFont(_:_:_:_:)`](ctfontcreatewithplatformfont(________)~e66fd5.md) — Creates a new font reference from an ATS font reference. *(deprecated)*
- [`CTFontCreateWithQuickdrawInstance(_:_:_:_:)`](ctfontcreatewithquickdrawinstance(________)~536560.md) — Returns a font reference for the given QuickDraw instance. *(deprecated)*
