---
title: "CFNumberFormatterCreateStringWithNumber(_:_:_:)"
path: /documentation/corefoundation/cfnumberformattercreatestringwithnumber(_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfnumberformattercreatestringwithnumber(_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFNumberFormatterCreateStringWithNumber(_:_:_:)

*Function*

Returns a string representation of the given number using the specified number formatter.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFNumberFormatterCreateStringWithNumber(_ allocator: CFAllocator!, _ formatter: CFNumberFormatter!, _ number: CFNumber!) -> CFString!
```

## Parameters

- `allocator`: The allocator to use to allocate memory for the new object. Pass `NULL` or [`kCFAllocatorDefault`](kcfallocatordefault.md) to use the current default allocator.
- `formatter`: The number formatter to use.
- `number`: The number from which to create a string representation.

## Return Value

A new string that represents the given number in the specified format. Returns `NULL` if there was a problem creating the string. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## See Also

### Formatting Values

- [`CFNumberFormatterCreateNumberFromString(_:_:_:_:_:)`](cfnumberformattercreatenumberfromstring(__________)~010cc4.md) — Returns a number object representing a given string.
- [`CFNumberFormatterCreateStringWithValue(_:_:_:_:)`](cfnumberformattercreatestringwithvalue(________)~e81ae2.md) — Returns a string representation of the given number or value using the specified number formatter.
- [`CFNumberFormatterGetDecimalInfoForCurrencyCode(_:_:_:)`](cfnumberformattergetdecimalinfoforcurrencycode(______)~d7cbfd.md) — Returns the number of fraction digits that should be displayed, and the rounding increment, for a given currency.
- [`CFNumberFormatterGetValueFromString(_:_:_:_:_:)`](cfnumberformattergetvaluefromstring(__________)~de535e.md) — Returns a number or value representing a given string.
