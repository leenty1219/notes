---
title: "CTFontCopySupportedLanguages(_:)"
path: /documentation/coretext/ctfontcopysupportedlanguages(_:)
url: https://developer.apple.com/documentation/coretext/ctfontcopysupportedlanguages(_:)
kind: func
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTFontCopySupportedLanguages(_:)

*Function*

Returns an array of languages supported by the font.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTFontCopySupportedLanguages(_ font: CTFont) -> CFArray
```

## Parameters

- `font`: The font reference.

## Return Value

A retained reference to an array of languages supported by the font. The array contains language identifier strings as `CFStringRef` objects. The format of the language identifier conforms to the RFC 3066bis standard.

## See Also

### Working With Encoding

- [`CTFontCopyCharacterSet(_:)`](ctfontcopycharacterset(__)~5907c1.md) — Returns the Unicode character set of the font.
- [`CTFontGetStringEncoding(_:)`](ctfontgetstringencoding(__)~958b97.md) — Returns the best string encoding for legacy format support.
