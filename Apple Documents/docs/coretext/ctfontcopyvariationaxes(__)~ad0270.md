---
title: "CTFontCopyVariationAxes(_:)"
path: /documentation/coretext/ctfontcopyvariationaxes(_:)
url: https://developer.apple.com/documentation/coretext/ctfontcopyvariationaxes(_:)
kind: func
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTFontCopyVariationAxes(_:)

*Function*

Returns an array of variation axes.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTFontCopyVariationAxes(_ font: CTFont) -> CFArray?
```

## Parameters

- `font`: The font reference.

## Return Value

An array of variation axes dictionaries. Each variation axis dictionary contains the five variation axis keys listed in [Font Variation Axis Dictionary Keys](font-variation-axis-dictionary-keys.md).

## See Also

### Working With Font Variations

- [`CTFontCopyVariation(_:)`](ctfontcopyvariation(__)~da4a66.md) — Returns a variation dictionary from the font reference.
