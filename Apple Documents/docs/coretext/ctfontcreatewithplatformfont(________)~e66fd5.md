---
title: "CTFontCreateWithPlatformFont(_:_:_:_:)"
path: /documentation/coretext/ctfontcreatewithplatformfont(_:_:_:_:)
url: https://developer.apple.com/documentation/coretext/ctfontcreatewithplatformfont(_:_:_:_:)
kind: func
module: Core Text
platforms: "macOS 10.5+ (deprecated 11.0)"
---

# CTFontCreateWithPlatformFont(_:_:_:_:)

*Function*

Creates a new font reference from an ATS font reference.

**Availability:** macOS 10.5+ (deprecated 11.0)

```swift
func CTFontCreateWithPlatformFont(_ platformFont: ATSFontRef, _ size: CGFloat, _ matrix: UnsafePointer<CGAffineTransform>?, _ attributes: CTFontDescriptor?) -> CTFont?
```

## Parameters

- `platformFont`: A valid [`ATSFontRef`](atsfontref.md) object.
- `size`: The point size for the font reference. If `0.0` is specified the default font size of 12.0 is used.
- `matrix`: The transformation matrix for the font.  In most cases, set this parameter to be `NULL`.  If `NULL`, the identity matrix is used. Optional.
- `attributes`: A [`CTFontDescriptor`](ctfontdescriptor.md) containing additional attributes that should be matched. Optional.

## Return Value

A new font reference for an [`ATSFontRef`](atsfontref.md) with the specified size, matrix, and additional attributes.

## See Also

### Converting Fonts

- [`CTFontCopyGraphicsFont(_:_:)`](ctfontcopygraphicsfont(____)~883439.md) — Returns a Core Graphics font reference and attributes.
- [`CTFontCreateWithGraphicsFont(_:_:_:_:)`](ctfontcreatewithgraphicsfont(________)~3eb56e.md) — Creates a new font reference from an existing Core Graphics font reference.
- [`CTFontGetPlatformFont(_:_:)`](ctfontgetplatformfont(____)~cb0ca3.md) — Returns an ATS font reference and attributes. *(deprecated)*
- [`CTFontCreateWithQuickdrawInstance(_:_:_:_:)`](ctfontcreatewithquickdrawinstance(________)~536560.md) — Returns a font reference for the given QuickDraw instance. *(deprecated)*
