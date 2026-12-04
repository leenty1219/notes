---
title: "CFNumberFormatterSetFormat(_:_:)"
path: /documentation/corefoundation/cfnumberformattersetformat(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfnumberformattersetformat(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFNumberFormatterSetFormat(_:_:)

*Function*

Sets the format string of a number formatter.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFNumberFormatterSetFormat(_ formatter: CFNumberFormatter!, _ formatString: CFString!)
```

## Parameters

- `formatter`: The number formatter to modify.
- `formatString`: The format string to be used by `formatter`. See [Creating and Using CFNumberFormatter Objects](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFDataFormatting/Articles/dfCreatingCFNumberFormatters.html#//apple_ref/doc/uid/TP40002342) for more information.

## Discussion

The format string may override other properties previously set using other functions. If this function is not called, the default value of the format string is derived from the number formatter’s style.

## See Also

### Configuring a Number Formatter

- [`CFNumberFormatterSetProperty(_:_:_:)`](cfnumberformattersetproperty(______)~d12299.md) — Sets a number formatter property using a key-value pair.
