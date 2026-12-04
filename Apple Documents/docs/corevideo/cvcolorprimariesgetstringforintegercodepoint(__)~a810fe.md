---
title: "CVColorPrimariesGetStringForIntegerCodePoint(_:)"
path: /documentation/corevideo/cvcolorprimariesgetstringforintegercodepoint(_:)
url: https://developer.apple.com/documentation/corevideo/cvcolorprimariesgetstringforintegercodepoint(_:)
kind: func
module: Core Video
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# CVColorPrimariesGetStringForIntegerCodePoint(_:)

*Function*

Returns the Core Video color primaries string corresponding to the standard integer code point that you specify.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
func CVColorPrimariesGetStringForIntegerCodePoint(_ colorPrimariesCodePoint: Int32) -> Unmanaged<CFString>?
```

## Parameters

- `colorPrimariesCodePoint`: The standard integer code point.

## Return Value

The color primaries string corresponding to the code point (See [Image Buffer Color Primaries Constants](image-buffer-color-primaries-constants.md) for possible values.), or [`nil`](../objectivec/nil-227m0.md) if the code point is `2` (unknown) or the system doesn’t recognize it.

## See Also

### Converting between strings and integer code points

- [`CVColorPrimariesGetIntegerCodePointForString(_:)`](cvcolorprimariesgetintegercodepointforstring(__)~53fd4d.md) — Returns the standard integer code point corresponding to the Core Video color primaries constant string that you specify.
- [`CVTransferFunctionGetIntegerCodePointForString(_:)`](cvtransferfunctiongetintegercodepointforstring(__)~aba5f8.md) — Returns the standard integer code point corresponding to the Core Video transfer function string that you specify.
- [`CVTransferFunctionGetStringForIntegerCodePoint(_:)`](cvtransferfunctiongetstringforintegercodepoint(__)~a7902d.md) — Returns the Core Video transfer function string corresponding to the standard integer code point that you specify.
- [`CVYCbCrMatrixGetIntegerCodePointForString(_:)`](cvycbcrmatrixgetintegercodepointforstring(__)~7cf120.md) — Returns the standard integer code point corresponding to the Core Video YCbCr matrix string that you specify.
- [`CVYCbCrMatrixGetStringForIntegerCodePoint(_:)`](cvycbcrmatrixgetstringforintegercodepoint(__)~dc9f6e.md) — Returns the Core Video YCbCr matrix string corresponding to the standard integer code point that you specify.
