---
title: "CTFontCopyPostScriptName(_:)"
path: /documentation/coretext/ctfontcopypostscriptname(_:)
url: https://developer.apple.com/documentation/coretext/ctfontcopypostscriptname(_:)
kind: func
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTFontCopyPostScriptName(_:)

*Function*

Returns the PostScript name of the given font.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTFontCopyPostScriptName(_ font: CTFont) -> CFString
```

## Parameters

- `font`: The font reference.

## Return Value

A retained reference to the PostScript name of the font.

## See Also

### Getting Font Names

- [`CTFontCopyFamilyName(_:)`](ctfontcopyfamilyname(__)~14f448.md) — Returns the family name of the given font.
- [`CTFontCopyFullName(_:)`](ctfontcopyfullname(__)~09d615.md) — Returns the full name of the given font.
- [`CTFontCopyDisplayName(_:)`](ctfontcopydisplayname(__)~b5c5c9.md) — Returns the display name of the given font.
- [`CTFontCopyName(_:_:)`](ctfontcopyname(____)~d97ae3.md) — Returns a reference to the requested name of the given font.
- [`CTFontCopyLocalizedName(_:_:_:)`](ctfontcopylocalizedname(______)~bc47cd.md) — Returns a reference to a localized name for the given font.
