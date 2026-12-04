---
title: "CFNumberFormatterGetFormat(_:)"
path: /documentation/corefoundation/cfnumberformattergetformat(_:)
url: https://developer.apple.com/documentation/corefoundation/cfnumberformattergetformat(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFNumberFormatterGetFormat(_:)

*Function*

Returns a format string for the given number formatter object.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFNumberFormatterGetFormat(_ formatter: CFNumberFormatter!) -> CFString!
```

## Parameters

- `formatter`: The number formatter to examine.

## Return Value

The format string for `formatter` as was specified by calling the [`CFNumberFormatterSetFormat(_:_:)`](cfnumberformattersetformat(____)~f50e00.md) function, or derived from the number formatter’s style. See [Creating and Using CFNumberFormatter Objects](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFDataFormatting/Articles/dfCreatingCFNumberFormatters.html#//apple_ref/doc/uid/TP40002342) for more information. Ownership follows the [The Get Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-SW1).

## See Also

### Examining a Number Formatter

- [`CFNumberFormatterCopyProperty(_:_:)`](cfnumberformattercopyproperty(____)~61732d.md) — Returns a copy of a number formatter’s value for a given key.
- [`CFNumberFormatterGetLocale(_:)`](cfnumberformattergetlocale(__)~ff80c1.md) — Returns the locale object used to create the given number formatter object.
- [`CFNumberFormatterGetStyle(_:)`](cfnumberformattergetstyle(__)~477fb3.md) — Returns the number style used to create the given number formatter object.
