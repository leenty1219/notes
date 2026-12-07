---
title: "CFNumberFormatterCreateStringWithValue(_:_:_:_:)"
path: /documentation/corefoundation/cfnumberformattercreatestringwithvalue(_:_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfnumberformattercreatestringwithvalue(_:_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFNumberFormatterCreateStringWithValue(_:_:_:_:)

*Function*

Returns a string representation of the given number or value using the specified number formatter.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFNumberFormatterCreateStringWithValue(_ allocator: CFAllocator!, _ formatter: CFNumberFormatter!, _ numberType: CFNumberType, _ valuePtr: UnsafeRawPointer!) -> CFString!
```

## Parameters

- `allocator`: The allocator to use to allocate memory for the new object. Pass `NULL` or [`kCFAllocatorDefault`](kcfallocatordefault.md) to use the current default allocator.
- `formatter`: The number formatter to use.
- `numberType`: The type of value that `valuePtr` references. Valid values are listed in [`CFNumberType`](cfnumbertype.md).
- `valuePtr`: A pointer to the value to be converted.

## Return Value

A new string that represents the given number or value formatted by `formatter`. Returns `NULL` if there was a problem creating the object. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## See Also

### Formatting Values

- [`CFNumberFormatterCreateNumberFromString(_:_:_:_:_:)`](cfnumberformattercreatenumberfromstring(__________)~010cc4.md) — Returns a number object representing a given string.
- [`CFNumberFormatterCreateStringWithNumber(_:_:_:)`](cfnumberformattercreatestringwithnumber(______)~1ed127.md) — Returns a string representation of the given number using the specified number formatter.
- [`CFNumberFormatterGetDecimalInfoForCurrencyCode(_:_:_:)`](cfnumberformattergetdecimalinfoforcurrencycode(______)~d7cbfd.md) — Returns the number of fraction digits that should be displayed, and the rounding increment, for a given currency.
- [`CFNumberFormatterGetValueFromString(_:_:_:_:_:)`](cfnumberformattergetvaluefromstring(__________)~de535e.md) — Returns a number or value representing a given string.
