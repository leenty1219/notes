---
title: "CFLocaleCopyISOLanguageCodes()"
path: /documentation/corefoundation/cflocalecopyisolanguagecodes()
url: https://developer.apple.com/documentation/corefoundation/cflocalecopyisolanguagecodes()
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFLocaleCopyISOLanguageCodes()

*Function*

Returns an array of CFString objects that represents all known legal ISO language codes.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFLocaleCopyISOLanguageCodes() -> CFArray!
```

## Return Value

An array of CFString objects that represents all known legal ISO language codes. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## Discussion

Note: many of these will not have any supporting locale data in macOS.

## See Also

### Getting ISO Information

- [`CFLocaleCopyISOCountryCodes()`](cflocalecopyisocountrycodes().md) — Returns an array of CFString objects that represents all known legal ISO country codes.
- [`CFLocaleCopyISOCurrencyCodes()`](cflocalecopyisocurrencycodes().md) — Returns an array of CFString objects that represents all known legal ISO currency codes.
- [`CFLocaleCopyCommonISOCurrencyCodes()`](cflocalecopycommonisocurrencycodes().md) — Returns an array of strings that represents ISO currency codes for currencies in common use.
