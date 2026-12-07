---
title: "CFNumberFormatterGetStyle(_:)"
path: /documentation/corefoundation/cfnumberformattergetstyle(_:)
url: https://developer.apple.com/documentation/corefoundation/cfnumberformattergetstyle(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFNumberFormatterGetStyle(_:)

*Function*

Returns the number style used to create the given number formatter object.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFNumberFormatterGetStyle(_ formatter: CFNumberFormatter!) -> CFNumberFormatterStyle
```

## Parameters

- `formatter`: The number formatter to examine.

## Return Value

The number style used to create `formatter`.

## See Also

### Examining a Number Formatter

- [`CFNumberFormatterCopyProperty(_:_:)`](cfnumberformattercopyproperty(____)~61732d.md) — Returns a copy of a number formatter’s value for a given key.
- [`CFNumberFormatterGetFormat(_:)`](cfnumberformattergetformat(__)~919737.md) — Returns a format string for the given number formatter object.
- [`CFNumberFormatterGetLocale(_:)`](cfnumberformattergetlocale(__)~ff80c1.md) — Returns the locale object used to create the given number formatter object.
