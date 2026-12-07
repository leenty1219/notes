---
title: "number(from:)"
path: /documentation/foundation/numberformatter/number(from:)
url: https://developer.apple.com/documentation/foundation/numberformatter/number(from:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# number(from:)

*Instance Method*

Returns an [`NSNumber`](../nsnumber.md) object created by parsing a given string.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func number(from string: String) -> NSNumber?
```

## Parameters

- `string`: An [`NSString`](../nsstring.md) object that is parsed to generate the returned number object.

## Return Value

An [`NSNumber`](../nsnumber.md) object created by parsing `string` using the receiver’s format, or `nil` if no single number could be parsed.

## Discussion

If a string contains any characters other than numerical digits or locale-appropriate group or decimal separators, parsing will fail.

Any leading or trailing space separator characters in a string are ignored. For example, the strings “ 5”, “5 “, and “5” all produce the number `5`.

## See Also

### Converting Between Numbers and Strings

- [`getObjectValue(_:for:range:)`](getobjectvalue(__for_range_)~aa96df.md) — Returns by reference a cell-content object after creating it from a range of characters in a given string.
- [`string(from:)`](string(from_)~d8553b.md) — Returns a string containing the formatted value of the provided number object.
- [`localizedString(from:number:)`](localizedstring(from_number_)~9e858e.md) — Returns a localized number string with the specified style.
