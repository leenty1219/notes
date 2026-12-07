---
title: "CFDateFormatterGetLocale(_:)"
path: /documentation/corefoundation/cfdateformattergetlocale(_:)
url: https://developer.apple.com/documentation/corefoundation/cfdateformattergetlocale(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFDateFormatterGetLocale(_:)

*Function*

Returns the locale object used to create the given date formatter object.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFDateFormatterGetLocale(_ formatter: CFDateFormatter!) -> CFLocale!
```

## Parameters

- `formatter`: The date formatter object to examine.

## Return Value

The locale object used to create `formatter`. Ownership follows the [The Get Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-SW1).

## See Also

### Getting Information About a Date Formatter

- [`CFDateFormatterCopyProperty(_:_:)`](cfdateformattercopyproperty(____)~a67ccb.md) — Returns a copy of a date formatter’s value for a given key.
- [`CFDateFormatterGetDateStyle(_:)`](cfdateformattergetdatestyle(__)~d9fa2f.md) — Returns the date style used to create the given date formatter object.
- [`CFDateFormatterGetFormat(_:)`](cfdateformattergetformat(__)~03d232.md) — Returns a format string for the given date formatter object.
- [`CFDateFormatterGetTimeStyle(_:)`](cfdateformattergettimestyle(__)~9ef911.md) — Returns the time style used to create the given date formatter object.
