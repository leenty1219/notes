---
title: "CTFontCopyName(_:_:)"
path: /documentation/coretext/ctfontcopyname(_:_:)
url: https://developer.apple.com/documentation/coretext/ctfontcopyname(_:_:)
kind: func
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTFontCopyName(_:_:)

*Function*

Returns a reference to the requested name of the given font.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTFontCopyName(_ font: CTFont, _ nameKey: CFString) -> CFString?
```

## Parameters

- `font`: The font reference.
- `nameKey`: The name specifier. See [Name Specifier Constants](name-specifier-constants.md) for possible values.

## Return Value

The requested name for the font, or `NULL` if the font does not have an entry for the requested name. The Unicode version of the name is preferred, otherwise the first available version is returned.

## See Also

### Getting Font Names

- [`CTFontCopyPostScriptName(_:)`](ctfontcopypostscriptname(__)~cb14e2.md) — Returns the PostScript name of the given font.
- [`CTFontCopyFamilyName(_:)`](ctfontcopyfamilyname(__)~14f448.md) — Returns the family name of the given font.
- [`CTFontCopyFullName(_:)`](ctfontcopyfullname(__)~09d615.md) — Returns the full name of the given font.
- [`CTFontCopyDisplayName(_:)`](ctfontcopydisplayname(__)~b5c5c9.md) — Returns the display name of the given font.
- [`CTFontCopyLocalizedName(_:_:_:)`](ctfontcopylocalizedname(______)~bc47cd.md) — Returns a reference to a localized name for the given font.
