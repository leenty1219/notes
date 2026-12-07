---
title: "CFLocaleCopyDisplayNameForPropertyValue(_:_:_:)"
path: /documentation/corefoundation/cflocalecopydisplaynameforpropertyvalue(_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cflocalecopydisplaynameforpropertyvalue(_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFLocaleCopyDisplayNameForPropertyValue(_:_:_:)

*Function*

Returns the display name for the given value.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFLocaleCopyDisplayNameForPropertyValue(_ displayLocale: CFLocale!, _ key: CFLocaleKey!, _ value: CFString!) -> CFString!
```

## Parameters

- `displayLocale`: A locale object.
- `key`: A string that identifies the type that `value` is. It must be one of the standard locale property keys (see [Locale Property Keys](locale-property-keys.md)).
- `value`: The value for which the display name is required.

## Return Value

The display name for `value`. Returns `NULL` if there was a problem creating the object. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## Discussion

Note that not all locale property keys have values with display name values.

## See Also

### Getting Information About a Locale

- [`CFLocaleGetValue(_:_:)`](cflocalegetvalue(____)~e28f38.md) — Returns the corresponding value for the given key of a locale’s key-value pair.
- [`CFLocaleGetIdentifier(_:)`](cflocalegetidentifier(__)~a3d1d0.md) — Returns the given locale’s identifier.
