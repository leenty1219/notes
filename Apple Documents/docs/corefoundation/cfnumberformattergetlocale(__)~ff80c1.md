---
title: "CFNumberFormatterGetLocale(_:)"
path: /documentation/corefoundation/cfnumberformattergetlocale(_:)
url: https://developer.apple.com/documentation/corefoundation/cfnumberformattergetlocale(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFNumberFormatterGetLocale(_:)

*Function*

Returns the locale object used to create the given number formatter object.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFNumberFormatterGetLocale(_ formatter: CFNumberFormatter!) -> CFLocale!
```

## Parameters

- `formatter`: The number formatter to examine.

## Return Value

The locale used to create `formatter`. Ownership follows the [The Get Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-SW1).

## See Also

### Examining a Number Formatter

- [`CFNumberFormatterCopyProperty(_:_:)`](cfnumberformattercopyproperty(____)~61732d.md) — Returns a copy of a number formatter’s value for a given key.
- [`CFNumberFormatterGetFormat(_:)`](cfnumberformattergetformat(__)~919737.md) — Returns a format string for the given number formatter object.
- [`CFNumberFormatterGetStyle(_:)`](cfnumberformattergetstyle(__)~477fb3.md) — Returns the number style used to create the given number formatter object.
