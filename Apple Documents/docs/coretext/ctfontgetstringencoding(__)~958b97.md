---
title: "CTFontGetStringEncoding(_:)"
path: /documentation/coretext/ctfontgetstringencoding(_:)
url: https://developer.apple.com/documentation/coretext/ctfontgetstringencoding(_:)
kind: func
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTFontGetStringEncoding(_:)

*Function*

Returns the best string encoding for legacy format support.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTFontGetStringEncoding(_ font: CTFont) -> CFStringEncoding
```

## Parameters

- `font`: The font reference.

## Return Value

The best string encoding for the font.

## See Also

### Working With Encoding

- [`CTFontCopyCharacterSet(_:)`](ctfontcopycharacterset(__)~5907c1.md) — Returns the Unicode character set of the font.
- [`CTFontCopySupportedLanguages(_:)`](ctfontcopysupportedlanguages(__)~8e2bc2.md) — Returns an array of languages supported by the font.
