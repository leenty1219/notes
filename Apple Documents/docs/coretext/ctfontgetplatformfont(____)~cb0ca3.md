---
title: "CTFontGetPlatformFont(_:_:)"
path: /documentation/coretext/ctfontgetplatformfont(_:_:)
url: https://developer.apple.com/documentation/coretext/ctfontgetplatformfont(_:_:)
kind: func
module: Core Text
platforms: "macOS 10.5+ (deprecated 11.0)"
---

# CTFontGetPlatformFont(_:_:)

*Function*

Returns an ATS font reference and attributes.

**Availability:** macOS 10.5+ (deprecated 11.0)

```swift
func CTFontGetPlatformFont(_ font: CTFont, _ attributes: UnsafeMutablePointer<Unmanaged<CTFontDescriptor>?>?) -> ATSFontRef
```

## Parameters

- `font`: The font reference.
- `attributes`: On output, points to a font descriptor containing additional attributes from the font. Can be `NULL`. Must be released by the caller.

## Return Value

An [`ATSFontRef`](atsfontref.md) object for the given font reference.

## See Also

### Converting Fonts

- [`CTFontCopyGraphicsFont(_:_:)`](ctfontcopygraphicsfont(____)~883439.md) — Returns a Core Graphics font reference and attributes.
- [`CTFontCreateWithGraphicsFont(_:_:_:_:)`](ctfontcreatewithgraphicsfont(________)~3eb56e.md) — Creates a new font reference from an existing Core Graphics font reference.
- [`CTFontCreateWithPlatformFont(_:_:_:_:)`](ctfontcreatewithplatformfont(________)~e66fd5.md) — Creates a new font reference from an ATS font reference. *(deprecated)*
- [`CTFontCreateWithQuickdrawInstance(_:_:_:_:)`](ctfontcreatewithquickdrawinstance(________)~536560.md) — Returns a font reference for the given QuickDraw instance. *(deprecated)*
