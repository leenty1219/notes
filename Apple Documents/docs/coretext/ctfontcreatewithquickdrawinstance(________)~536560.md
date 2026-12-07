---
title: "CTFontCreateWithQuickdrawInstance(_:_:_:_:)"
path: /documentation/coretext/ctfontcreatewithquickdrawinstance(_:_:_:_:)
url: https://developer.apple.com/documentation/coretext/ctfontcreatewithquickdrawinstance(_:_:_:_:)
kind: func
module: Core Text
platforms: "macOS 10.5+ (deprecated 10.15)"
---

# CTFontCreateWithQuickdrawInstance(_:_:_:_:)

*Function*

Returns a font reference for the given QuickDraw instance.

**Availability:** macOS 10.5+ (deprecated 10.15)

```swift
func CTFontCreateWithQuickdrawInstance(_ name: ConstStr255Param?, _ identifier: Int16, _ style: UInt8, _ size: CGFloat) -> CTFont
```

## Parameters

- `name`: The QuickDraw font name. If zero length, `identifier` must be specified.
- `identifier`: The QuickDraw font identifier. Can be `0`, but if so, `name` must be specified.
- `style`: The QuickDraw font style.
- `size`: The point size for the font reference. If `0.0` is specified, the default size of 12.0 is used.

## Return Value

The best font instance matching the QuickDraw instance information.

## Discussion

This function is provided for compatibility support between Core Text and clients needing to support QuickDraw-style font references. QuickDraw is a deprecated technology in macOS 10.4 and later.

## See Also

### Converting Fonts

- [`CTFontCopyGraphicsFont(_:_:)`](ctfontcopygraphicsfont(____)~883439.md) — Returns a Core Graphics font reference and attributes.
- [`CTFontCreateWithGraphicsFont(_:_:_:_:)`](ctfontcreatewithgraphicsfont(________)~3eb56e.md) — Creates a new font reference from an existing Core Graphics font reference.
- [`CTFontGetPlatformFont(_:_:)`](ctfontgetplatformfont(____)~cb0ca3.md) — Returns an ATS font reference and attributes. *(deprecated)*
- [`CTFontCreateWithPlatformFont(_:_:_:_:)`](ctfontcreatewithplatformfont(________)~e66fd5.md) — Creates a new font reference from an ATS font reference. *(deprecated)*
