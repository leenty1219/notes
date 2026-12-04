---
title: "CFLocaleCreateLocaleIdentifierFromWindowsLocaleCode(_:_:)"
path: /documentation/corefoundation/cflocalecreatelocaleidentifierfromwindowslocalecode(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cflocalecreatelocaleidentifierfromwindowslocalecode(_:_:)
kind: func
module: Core Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CFLocaleCreateLocaleIdentifierFromWindowsLocaleCode(_:_:)

*Function*

Returns a locale identifier from a Windows locale code.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CFLocaleCreateLocaleIdentifierFromWindowsLocaleCode(_ allocator: CFAllocator!, _ lcid: UInt32) -> CFLocaleIdentifier!
```

## Parameters

- `allocator`: The allocator to use to allocate memory for the new object. Pass `NULL` or kCFAllocatorDefault to use the current default allocator.
- `lcid`: The Windows locale code.

## Return Value

The locale identifier.

## See Also

### Getting and Creating Locale Identifiers

- [`CFLocaleCreateCanonicalLocaleIdentifierFromScriptManagerCodes(_:_:_:)`](cflocalecreatecanonicallocaleidentifierfromscriptmanagercodes(______)~644cac.md) — Returns a canonical locale identifier from given language and region codes.
- [`CFLocaleCreateCanonicalLanguageIdentifierFromString(_:_:)`](cflocalecreatecanonicallanguageidentifierfromstring(____)~668306.md) — Returns a canonical language identifier by mapping an arbitrary locale identification string to the canonical identifier
- [`CFLocaleCreateCanonicalLocaleIdentifierFromString(_:_:)`](cflocalecreatecanonicallocaleidentifierfromstring(____)~0723a1.md) — Returns a canonical locale identifier by mapping an arbitrary locale identification string to the canonical identifier.
- [`CFLocaleCreateComponentsFromLocaleIdentifier(_:_:)`](cflocalecreatecomponentsfromlocaleidentifier(____)~e50e6d.md) — Returns a dictionary containing the result from parsing a locale ID consisting of language, script, country or region, variant, and keyword/value pairs.
- [`CFLocaleCreateLocaleIdentifierFromComponents(_:_:)`](cflocalecreatelocaleidentifierfromcomponents(____)~cff90c.md) — Returns a locale identifier consisting of language, script, country or region, variant, and keyword/value pairs derived from a dictionary containing the source information.
- [`CFLocaleGetWindowsLocaleCodeFromLocaleIdentifier(_:)`](cflocalegetwindowslocalecodefromlocaleidentifier(__)~905529.md) — Returns a Windows locale code from the locale identifier.
