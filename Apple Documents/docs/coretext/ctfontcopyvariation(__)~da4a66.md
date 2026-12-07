---
title: "CTFontCopyVariation(_:)"
path: /documentation/coretext/ctfontcopyvariation(_:)
url: https://developer.apple.com/documentation/coretext/ctfontcopyvariation(_:)
kind: func
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTFontCopyVariation(_:)

*Function*

Returns a variation dictionary from the font reference.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTFontCopyVariation(_ font: CTFont) -> CFDictionary?
```

## Parameters

- `font`: The font reference.

## Return Value

The current variation instance as a dictionary.

## Discussion

The keys for each variation correspond to the variation identifier obtained via [`kCTFontVariationAxisIdentifierKey`](kctfontvariationaxisidentifierkey.md), which represents the four-character axis code as a CFNumber object.

## See Also

### Working With Font Variations

- [`CTFontCopyVariationAxes(_:)`](ctfontcopyvariationaxes(__)~ad0270.md) — Returns an array of variation axes.
