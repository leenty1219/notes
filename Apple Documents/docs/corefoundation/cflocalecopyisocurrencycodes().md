---
title: "CFLocaleCopyISOCurrencyCodes()"
path: /documentation/corefoundation/cflocalecopyisocurrencycodes()
url: https://developer.apple.com/documentation/corefoundation/cflocalecopyisocurrencycodes()
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFLocaleCopyISOCurrencyCodes()

*Function*

Returns an array of CFString objects that represents all known legal ISO currency codes.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFLocaleCopyISOCurrencyCodes() -> CFArray!
```

## Return Value

An array of CFString objects that represents all known legal ISO currency codes.Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## Discussion

Note: many of these will not have any supporting locale data in macOS.

## See Also

### Getting ISO Information

- [`CFLocaleCopyISOCountryCodes()`](cflocalecopyisocountrycodes().md) — Returns an array of CFString objects that represents all known legal ISO country codes.
- [`CFLocaleCopyISOLanguageCodes()`](cflocalecopyisolanguagecodes().md) — Returns an array of CFString objects that represents all known legal ISO language codes.
- [`CFLocaleCopyCommonISOCurrencyCodes()`](cflocalecopycommonisocurrencycodes().md) — Returns an array of strings that represents ISO currency codes for currencies in common use.
