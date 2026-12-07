---
title: "CFNumberFormatterGetDecimalInfoForCurrencyCode(_:_:_:)"
path: /documentation/corefoundation/cfnumberformattergetdecimalinfoforcurrencycode(_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfnumberformattergetdecimalinfoforcurrencycode(_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFNumberFormatterGetDecimalInfoForCurrencyCode(_:_:_:)

*Function*

Returns the number of fraction digits that should be displayed, and the rounding increment, for a given currency.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFNumberFormatterGetDecimalInfoForCurrencyCode(_ currencyCode: CFString!, _ defaultFractionDigits: UnsafeMutablePointer<Int32>!, _ roundingIncrement: UnsafeMutablePointer<Double>!) -> Bool
```

## Parameters

- `currencyCode`: A string containing a ISO 4217 3-letter currency code. For example, AUD for Australian Dollars, EUR for Euros.
- `defaultFractionDigits`: Upon return, contains the number of fraction digits that should be displayed for the currency specified by `currencyCode`.
- `roundingIncrement`: Upon return, contains the rounding increment for the currency specified by `currencyCode`, or `0.0` if no rounding is done by the currency.

## Return Value

`true` if the information was obtained successfully, otherwise `false` (for example, if the currency code is unknown or the information is not available).

## Discussion

The returned values are not localized because these are properties of the currency.

## See Also

### Formatting Values

- [`CFNumberFormatterCreateNumberFromString(_:_:_:_:_:)`](cfnumberformattercreatenumberfromstring(__________)~010cc4.md) — Returns a number object representing a given string.
- [`CFNumberFormatterCreateStringWithNumber(_:_:_:)`](cfnumberformattercreatestringwithnumber(______)~1ed127.md) — Returns a string representation of the given number using the specified number formatter.
- [`CFNumberFormatterCreateStringWithValue(_:_:_:_:)`](cfnumberformattercreatestringwithvalue(________)~e81ae2.md) — Returns a string representation of the given number or value using the specified number formatter.
- [`CFNumberFormatterGetValueFromString(_:_:_:_:_:)`](cfnumberformattergetvaluefromstring(__________)~de535e.md) — Returns a number or value representing a given string.
