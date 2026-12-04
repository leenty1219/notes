---
title: "CFLocaleGetValue(_:_:)"
path: /documentation/corefoundation/cflocalegetvalue(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cflocalegetvalue(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFLocaleGetValue(_:_:)

*Function*

Returns the corresponding value for the given key of a locale’s key-value pair.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFLocaleGetValue(_ locale: CFLocale!, _ key: CFLocaleKey!) -> CFTypeRef!
```

## Parameters

- `locale`: The locale object to examine.
- `key`: The key for which to obtain the corresponding value. Possible values are described in [Locale Property Keys](locale-property-keys.md).

## Return Value

The value corresponding to the given key in locale. The value may be any type of CFType object. Ownership follows the [The Get Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-SW1).

## Discussion

Locale objects use key-value pairs to store property values. Use this function to get the value of a specific property.

## See Also

### Getting Information About a Locale

- [`CFLocaleCopyDisplayNameForPropertyValue(_:_:_:)`](cflocalecopydisplaynameforpropertyvalue(______)~d779c4.md) — Returns the display name for the given value.
- [`CFLocaleGetIdentifier(_:)`](cflocalegetidentifier(__)~a3d1d0.md) — Returns the given locale’s identifier.
