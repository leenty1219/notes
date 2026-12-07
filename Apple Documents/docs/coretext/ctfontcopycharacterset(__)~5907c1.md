---
title: "CTFontCopyCharacterSet(_:)"
path: /documentation/coretext/ctfontcopycharacterset(_:)
url: https://developer.apple.com/documentation/coretext/ctfontcopycharacterset(_:)
kind: func
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTFontCopyCharacterSet(_:)

*Function*

Returns the Unicode character set of the font.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTFontCopyCharacterSet(_ font: CTFont) -> CFCharacterSet
```

## Parameters

- `font`: The font reference.

## Return Value

A retained reference to the font’s character set.

## Discussion

The returned character set covers the nominal referenced by the font’s Unicode `'cmap’` table.

## See Also

### Working With Encoding

- [`CTFontGetStringEncoding(_:)`](ctfontgetstringencoding(__)~958b97.md) — Returns the best string encoding for legacy format support.
- [`CTFontCopySupportedLanguages(_:)`](ctfontcopysupportedlanguages(__)~8e2bc2.md) — Returns an array of languages supported by the font.
