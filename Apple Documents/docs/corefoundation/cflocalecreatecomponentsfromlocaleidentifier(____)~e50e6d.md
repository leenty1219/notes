---
title: "CFLocaleCreateComponentsFromLocaleIdentifier(_:_:)"
path: /documentation/corefoundation/cflocalecreatecomponentsfromlocaleidentifier(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cflocalecreatecomponentsfromlocaleidentifier(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFLocaleCreateComponentsFromLocaleIdentifier(_:_:)

*Function*

Returns a dictionary containing the result from parsing a locale ID consisting of language, script, country or region, variant, and keyword/value pairs.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFLocaleCreateComponentsFromLocaleIdentifier(_ allocator: CFAllocator!, _ localeID: CFLocaleIdentifier!) -> CFDictionary!
```

## Parameters

- `allocator`: The allocator to use to allocate memory for the new object. Pass `NULL` or `kCFAllocatorDefault` to use the current default allocator.
- `localeID`: The locale ID to use when creating the locale dictionary.

## Return Value

A dictionary containing the result from parsing a locale ID consisting of language, script, country or region, variant, and keyword/value pairs. Returns `NULL` if there was a problem creating the object. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## Discussion

The dictionary keys are the constant CFString objects that correspond to the locale ID components; the values correspond to constants where available. For example: the string “en_US@calendar=japanese” yields a dictionary with three entries: `kCFLocaleLanguageCode``=en`, `kCFLocaleCountryCode``=US`, and `kCFLocaleCalendarIdentifier``=``kCFJapaneseCalendar`. See also [`CFLocaleCreateLocaleIdentifierFromComponents(_:_:)`](cflocalecreatelocaleidentifierfromcomponents(____)~cff90c.md).

## See Also

### Getting and Creating Locale Identifiers

- [`CFLocaleCreateCanonicalLocaleIdentifierFromScriptManagerCodes(_:_:_:)`](cflocalecreatecanonicallocaleidentifierfromscriptmanagercodes(______)~644cac.md) — Returns a canonical locale identifier from given language and region codes.
- [`CFLocaleCreateCanonicalLanguageIdentifierFromString(_:_:)`](cflocalecreatecanonicallanguageidentifierfromstring(____)~668306.md) — Returns a canonical language identifier by mapping an arbitrary locale identification string to the canonical identifier
- [`CFLocaleCreateCanonicalLocaleIdentifierFromString(_:_:)`](cflocalecreatecanonicallocaleidentifierfromstring(____)~0723a1.md) — Returns a canonical locale identifier by mapping an arbitrary locale identification string to the canonical identifier.
- [`CFLocaleCreateLocaleIdentifierFromComponents(_:_:)`](cflocalecreatelocaleidentifierfromcomponents(____)~cff90c.md) — Returns a locale identifier consisting of language, script, country or region, variant, and keyword/value pairs derived from a dictionary containing the source information.
- [`CFLocaleCreateLocaleIdentifierFromWindowsLocaleCode(_:_:)`](cflocalecreatelocaleidentifierfromwindowslocalecode(____)~0b0610.md) — Returns a locale identifier from a Windows locale code.
- [`CFLocaleGetWindowsLocaleCodeFromLocaleIdentifier(_:)`](cflocalegetwindowslocalecodefromlocaleidentifier(__)~905529.md) — Returns a Windows locale code from the locale identifier.
