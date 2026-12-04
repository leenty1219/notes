---
title: "CFLocaleCreateCanonicalLocaleIdentifierFromString(_:_:)"
path: /documentation/corefoundation/cflocalecreatecanonicallocaleidentifierfromstring(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cflocalecreatecanonicallocaleidentifierfromstring(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFLocaleCreateCanonicalLocaleIdentifierFromString(_:_:)

*Function*

Returns a canonical locale identifier by mapping an arbitrary locale identification string to the canonical identifier.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFLocaleCreateCanonicalLocaleIdentifierFromString(_ allocator: CFAllocator!, _ localeIdentifier: CFString!) -> CFLocaleIdentifier!
```

## Parameters

- `allocator`: The allocator to use to allocate memory for the new object. Pass `NULL` or kCFAllocatorDefault to use the current default allocator.
- `localeIdentifier`: A string representation of an arbitrary locale identifier (for example, “English”).

## Return Value

A canonical locale identifier created by mapping the arbitrary locale identification string to the canonical identifier for the corresponding locale (for example, “en”). Returns `NULL` if there was a problem creating the object. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## See Also

### Getting and Creating Locale Identifiers

- [`CFLocaleCreateCanonicalLocaleIdentifierFromScriptManagerCodes(_:_:_:)`](cflocalecreatecanonicallocaleidentifierfromscriptmanagercodes(______)~644cac.md) — Returns a canonical locale identifier from given language and region codes.
- [`CFLocaleCreateCanonicalLanguageIdentifierFromString(_:_:)`](cflocalecreatecanonicallanguageidentifierfromstring(____)~668306.md) — Returns a canonical language identifier by mapping an arbitrary locale identification string to the canonical identifier
- [`CFLocaleCreateComponentsFromLocaleIdentifier(_:_:)`](cflocalecreatecomponentsfromlocaleidentifier(____)~e50e6d.md) — Returns a dictionary containing the result from parsing a locale ID consisting of language, script, country or region, variant, and keyword/value pairs.
- [`CFLocaleCreateLocaleIdentifierFromComponents(_:_:)`](cflocalecreatelocaleidentifierfromcomponents(____)~cff90c.md) — Returns a locale identifier consisting of language, script, country or region, variant, and keyword/value pairs derived from a dictionary containing the source information.
- [`CFLocaleCreateLocaleIdentifierFromWindowsLocaleCode(_:_:)`](cflocalecreatelocaleidentifierfromwindowslocalecode(____)~0b0610.md) — Returns a locale identifier from a Windows locale code.
- [`CFLocaleGetWindowsLocaleCodeFromLocaleIdentifier(_:)`](cflocalegetwindowslocalecodefromlocaleidentifier(__)~905529.md) — Returns a Windows locale code from the locale identifier.
