---
title: "CFLocaleGetWindowsLocaleCodeFromLocaleIdentifier(_:)"
path: /documentation/corefoundation/cflocalegetwindowslocalecodefromlocaleidentifier(_:)
url: https://developer.apple.com/documentation/corefoundation/cflocalegetwindowslocalecodefromlocaleidentifier(_:)
kind: func
module: Core Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CFLocaleGetWindowsLocaleCodeFromLocaleIdentifier(_:)

*Function*

Returns a Windows locale code from the locale identifier.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CFLocaleGetWindowsLocaleCodeFromLocaleIdentifier(_ localeIdentifier: CFLocaleIdentifier!) -> UInt32
```

## Parameters

- `localeIdentifier`: The locale identifier.

## Return Value

The Windows locale code.

## See Also

### Getting and Creating Locale Identifiers

- [`CFLocaleCreateCanonicalLocaleIdentifierFromScriptManagerCodes(_:_:_:)`](cflocalecreatecanonicallocaleidentifierfromscriptmanagercodes(______)~644cac.md) — Returns a canonical locale identifier from given language and region codes.
- [`CFLocaleCreateCanonicalLanguageIdentifierFromString(_:_:)`](cflocalecreatecanonicallanguageidentifierfromstring(____)~668306.md) — Returns a canonical language identifier by mapping an arbitrary locale identification string to the canonical identifier
- [`CFLocaleCreateCanonicalLocaleIdentifierFromString(_:_:)`](cflocalecreatecanonicallocaleidentifierfromstring(____)~0723a1.md) — Returns a canonical locale identifier by mapping an arbitrary locale identification string to the canonical identifier.
- [`CFLocaleCreateComponentsFromLocaleIdentifier(_:_:)`](cflocalecreatecomponentsfromlocaleidentifier(____)~e50e6d.md) — Returns a dictionary containing the result from parsing a locale ID consisting of language, script, country or region, variant, and keyword/value pairs.
- [`CFLocaleCreateLocaleIdentifierFromComponents(_:_:)`](cflocalecreatelocaleidentifierfromcomponents(____)~cff90c.md) — Returns a locale identifier consisting of language, script, country or region, variant, and keyword/value pairs derived from a dictionary containing the source information.
- [`CFLocaleCreateLocaleIdentifierFromWindowsLocaleCode(_:_:)`](cflocalecreatelocaleidentifierfromwindowslocalecode(____)~0b0610.md) — Returns a locale identifier from a Windows locale code.
