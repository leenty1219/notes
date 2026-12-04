---
title: "CTFontCopyGraphicsFont(_:_:)"
path: /documentation/coretext/ctfontcopygraphicsfont(_:_:)
url: https://developer.apple.com/documentation/coretext/ctfontcopygraphicsfont(_:_:)
kind: func
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTFontCopyGraphicsFont(_:_:)

*Function*

Returns a Core Graphics font reference and attributes.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTFontCopyGraphicsFont(_ font: CTFont, _ attributes: UnsafeMutablePointer<Unmanaged<CTFontDescriptor>?>?) -> CGFont
```

## Parameters

- `font`: The font reference.
- `attributes`: On output, points to a font descriptor containing additional attributes from the font. Can be `NULL`. Must be released by the caller.

## Return Value

A [`CGFont`](../coregraphics/cgfont.md) object for the given font reference.

## See Also

### Converting Fonts

- [`CTFontCreateWithGraphicsFont(_:_:_:_:)`](ctfontcreatewithgraphicsfont(________)~3eb56e.md) — Creates a new font reference from an existing Core Graphics font reference.
- [`CTFontGetPlatformFont(_:_:)`](ctfontgetplatformfont(____)~cb0ca3.md) — Returns an ATS font reference and attributes. *(deprecated)*
- [`CTFontCreateWithPlatformFont(_:_:_:_:)`](ctfontcreatewithplatformfont(________)~e66fd5.md) — Creates a new font reference from an ATS font reference. *(deprecated)*
- [`CTFontCreateWithQuickdrawInstance(_:_:_:_:)`](ctfontcreatewithquickdrawinstance(________)~536560.md) — Returns a font reference for the given QuickDraw instance. *(deprecated)*
