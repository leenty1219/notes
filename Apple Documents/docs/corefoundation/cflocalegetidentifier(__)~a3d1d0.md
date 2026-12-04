---
title: "CFLocaleGetIdentifier(_:)"
path: /documentation/corefoundation/cflocalegetidentifier(_:)
url: https://developer.apple.com/documentation/corefoundation/cflocalegetidentifier(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFLocaleGetIdentifier(_:)

*Function*

Returns the given locale’s identifier.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFLocaleGetIdentifier(_ locale: CFLocale!) -> CFLocaleIdentifier!
```

## Parameters

- `locale`: The locale object to examine.

## Return Value

A string representation of `locale`’s identifier. This may not be the same string that was used to create the locale—it may be canonicalized. Ownership follows the [The Get Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-SW1).

## See Also

### Getting Information About a Locale

- [`CFLocaleCopyDisplayNameForPropertyValue(_:_:_:)`](cflocalecopydisplaynameforpropertyvalue(______)~d779c4.md) — Returns the display name for the given value.
- [`CFLocaleGetValue(_:_:)`](cflocalegetvalue(____)~e28f38.md) — Returns the corresponding value for the given key of a locale’s key-value pair.
