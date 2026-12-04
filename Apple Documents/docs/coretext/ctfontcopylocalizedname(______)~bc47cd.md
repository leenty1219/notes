---
title: "CTFontCopyLocalizedName(_:_:_:)"
path: /documentation/coretext/ctfontcopylocalizedname(_:_:_:)
url: https://developer.apple.com/documentation/coretext/ctfontcopylocalizedname(_:_:_:)
kind: func
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTFontCopyLocalizedName(_:_:_:)

*Function*

Returns a reference to a localized name for the given font.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTFontCopyLocalizedName(_ font: CTFont, _ nameKey: CFString, _ actualLanguage: UnsafeMutablePointer<Unmanaged<CFString>?>?) -> CFString?
```

## Parameters

- `font`: The font reference.
- `nameKey`: The name specifier. See [Name Specifier Constants](name-specifier-constants.md) for possible values.
- `actualLanguage`: On output, points to the language string of the returned name string. The format of the language identifier conforms to the RFC 3066bis standard.

## Return Value

A specific localized name from the font reference or `NULL` if the font does not have an entry for the requested name key.

## Discussion

The name is localized based on the user’s global language preference precedence. That is, the user’s language preference is a list of languages in order of precedence. So, for example, if the list had Japanese and English, in that order, then a font that did not have Japanese name strings but had English strings would return the English strings.

## See Also

### Getting Font Names

- [`CTFontCopyPostScriptName(_:)`](ctfontcopypostscriptname(__)~cb14e2.md) — Returns the PostScript name of the given font.
- [`CTFontCopyFamilyName(_:)`](ctfontcopyfamilyname(__)~14f448.md) — Returns the family name of the given font.
- [`CTFontCopyFullName(_:)`](ctfontcopyfullname(__)~09d615.md) — Returns the full name of the given font.
- [`CTFontCopyDisplayName(_:)`](ctfontcopydisplayname(__)~b5c5c9.md) — Returns the display name of the given font.
- [`CTFontCopyName(_:_:)`](ctfontcopyname(____)~d97ae3.md) — Returns a reference to the requested name of the given font.
