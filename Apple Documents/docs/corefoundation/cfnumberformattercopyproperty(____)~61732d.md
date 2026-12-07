---
title: "CFNumberFormatterCopyProperty(_:_:)"
path: /documentation/corefoundation/cfnumberformattercopyproperty(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfnumberformattercopyproperty(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFNumberFormatterCopyProperty(_:_:)

*Function*

Returns a copy of a number formatter’s value for a given key.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFNumberFormatterCopyProperty(_ formatter: CFNumberFormatter!, _ key: CFNumberFormatterKey!) -> CFTypeRef!
```

## Parameters

- `formatter`: The number formatter to examine.
- `key`: A property key. See [Number Formatter Property Keys](number-formatter-property-keys.md) for valid values.

## Return Value

A `CFType` object that is a copy of the property value for `key`. Returns `NULL` if there is no value specified for `key`. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## See Also

### Examining a Number Formatter

- [`CFNumberFormatterGetFormat(_:)`](cfnumberformattergetformat(__)~919737.md) — Returns a format string for the given number formatter object.
- [`CFNumberFormatterGetLocale(_:)`](cfnumberformattergetlocale(__)~ff80c1.md) — Returns the locale object used to create the given number formatter object.
- [`CFNumberFormatterGetStyle(_:)`](cfnumberformattergetstyle(__)~477fb3.md) — Returns the number style used to create the given number formatter object.
