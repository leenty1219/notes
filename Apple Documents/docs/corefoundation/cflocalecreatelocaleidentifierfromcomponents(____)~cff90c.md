---
title: "CFLocaleCreateLocaleIdentifierFromComponents(_:_:)"
path: /documentation/corefoundation/cflocalecreatelocaleidentifierfromcomponents(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cflocalecreatelocaleidentifierfromcomponents(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFLocaleCreateLocaleIdentifierFromComponents(_:_:)

*Function*

Returns a locale identifier consisting of language, script, country or region, variant, and keyword/value pairs derived from a dictionary containing the source information.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFLocaleCreateLocaleIdentifierFromComponents(_ allocator: CFAllocator!, _ dictionary: CFDictionary!) -> CFLocaleIdentifier!
```

## Parameters

- `allocator`: The allocator to use to allocate memory for the new object. Pass `NULL` or kCFAllocatorDefault to use the current default allocator.
- `dictionary`: The dictionary to use when creating the locale identifier.

## Return Value

A locale identifier consisting of language, script, country or region, variant, and keyword/value pairs derived from `dictionary`. Returns `NULL` if there was a problem creating the string. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## Discussion

Reverses the actions of [`CFLocaleCreateComponentsFromLocaleIdentifier(_:_:)`](cflocalecreatecomponentsfromlocaleidentifier(____)~e50e6d.md), creating a single string from the data in the specified dictionary. For example, the dictionary {`kCFLocaleLanguageCode``=en``,` `kCFLocaleCountryCode``=US``,` `kCFLocaleCalendarIdentifier``=``kCFJapaneseCalendar``}` becomes `"en_US@calendar=japanese"`.

## See Also

### Getting and Creating Locale Identifiers

- [`CFLocaleCreateCanonicalLocaleIdentifierFromScriptManagerCodes(_:_:_:)`](cflocalecreatecanonicallocaleidentifierfromscriptmanagercodes(______)~644cac.md) — Returns a canonical locale identifier from given language and region codes.
- [`CFLocaleCreateCanonicalLanguageIdentifierFromString(_:_:)`](cflocalecreatecanonicallanguageidentifierfromstring(____)~668306.md) — Returns a canonical language identifier by mapping an arbitrary locale identification string to the canonical identifier
- [`CFLocaleCreateCanonicalLocaleIdentifierFromString(_:_:)`](cflocalecreatecanonicallocaleidentifierfromstring(____)~0723a1.md) — Returns a canonical locale identifier by mapping an arbitrary locale identification string to the canonical identifier.
- [`CFLocaleCreateComponentsFromLocaleIdentifier(_:_:)`](cflocalecreatecomponentsfromlocaleidentifier(____)~e50e6d.md) — Returns a dictionary containing the result from parsing a locale ID consisting of language, script, country or region, variant, and keyword/value pairs.
- [`CFLocaleCreateLocaleIdentifierFromWindowsLocaleCode(_:_:)`](cflocalecreatelocaleidentifierfromwindowslocalecode(____)~0b0610.md) — Returns a locale identifier from a Windows locale code.
- [`CFLocaleGetWindowsLocaleCodeFromLocaleIdentifier(_:)`](cflocalegetwindowslocalecodefromlocaleidentifier(__)~905529.md) — Returns a Windows locale code from the locale identifier.
