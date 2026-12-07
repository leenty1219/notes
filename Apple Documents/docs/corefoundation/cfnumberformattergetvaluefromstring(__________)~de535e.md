---
title: "CFNumberFormatterGetValueFromString(_:_:_:_:_:)"
path: /documentation/corefoundation/cfnumberformattergetvaluefromstring(_:_:_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfnumberformattergetvaluefromstring(_:_:_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFNumberFormatterGetValueFromString(_:_:_:_:_:)

*Function*

Returns a number or value representing a given string.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFNumberFormatterGetValueFromString(_ formatter: CFNumberFormatter!, _ string: CFString!, _ rangep: UnsafeMutablePointer<CFRange>!, _ numberType: CFNumberType, _ valuePtr: UnsafeMutableRawPointer!) -> Bool
```

## Parameters

- `formatter`: The number formatter to use.
- `string`: The string to parse.
- `rangep`: A reference to a range that specifies the substring of  `string` to be parsed. If `NULL`, the whole string is parsed. Upon return, contains the range of the actual extent of the parse (may be less than the given range).
- `numberType`: The type of value that `valuePtr` references. Valid values are listed in [`CFNumberType`](cfnumbertype.md).
- `valuePtr`: Upon return, contains a number or value representing the string in the specified format. You are responsible for releasing this value.

## Return Value

`true` if the string was parsed successfully, otherwise `false`.

## See Also

### Formatting Values

- [`CFNumberFormatterCreateNumberFromString(_:_:_:_:_:)`](cfnumberformattercreatenumberfromstring(__________)~010cc4.md) — Returns a number object representing a given string.
- [`CFNumberFormatterCreateStringWithNumber(_:_:_:)`](cfnumberformattercreatestringwithnumber(______)~1ed127.md) — Returns a string representation of the given number using the specified number formatter.
- [`CFNumberFormatterCreateStringWithValue(_:_:_:_:)`](cfnumberformattercreatestringwithvalue(________)~e81ae2.md) — Returns a string representation of the given number or value using the specified number formatter.
- [`CFNumberFormatterGetDecimalInfoForCurrencyCode(_:_:_:)`](cfnumberformattergetdecimalinfoforcurrencycode(______)~d7cbfd.md) — Returns the number of fraction digits that should be displayed, and the rounding increment, for a given currency.
