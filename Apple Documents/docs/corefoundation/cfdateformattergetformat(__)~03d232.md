---
title: "CFDateFormatterGetFormat(_:)"
path: /documentation/corefoundation/cfdateformattergetformat(_:)
url: https://developer.apple.com/documentation/corefoundation/cfdateformattergetformat(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFDateFormatterGetFormat(_:)

*Function*

Returns a format string for the given date formatter object.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFDateFormatterGetFormat(_ formatter: CFDateFormatter!) -> CFString!
```

## Parameters

- `formatter`: The date formatter to examine.

## Return Value

The format string for `formatter` as was specified by calling the [`CFDateFormatterSetFormat(_:_:)`](cfdateformattersetformat(____)~8df22f.md) function, or derived from the date formatter’s date or time styles. Ownership follows the [The Get Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-SW1).

## See Also

### Getting Information About a Date Formatter

- [`CFDateFormatterCopyProperty(_:_:)`](cfdateformattercopyproperty(____)~a67ccb.md) — Returns a copy of a date formatter’s value for a given key.
- [`CFDateFormatterGetDateStyle(_:)`](cfdateformattergetdatestyle(__)~d9fa2f.md) — Returns the date style used to create the given date formatter object.
- [`CFDateFormatterGetLocale(_:)`](cfdateformattergetlocale(__)~bf5cb9.md) — Returns the locale object used to create the given date formatter object.
- [`CFDateFormatterGetTimeStyle(_:)`](cfdateformattergettimestyle(__)~9ef911.md) — Returns the time style used to create the given date formatter object.
