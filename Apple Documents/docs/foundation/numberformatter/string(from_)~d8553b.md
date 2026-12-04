---
title: "string(from:)"
path: /documentation/foundation/numberformatter/string(from:)
url: https://developer.apple.com/documentation/foundation/numberformatter/string(from:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# string(from:)

*Instance Method*

Returns a string containing the formatted value of the provided number object.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func string(from number: NSNumber) -> String?
```

## Parameters

- `number`: An [`NSNumber`](../nsnumber.md) object that is parsed to create the returned string object.

## Return Value

A string containing the formatted value of `number` using the receiver’s current settings.

## See Also

### Converting Between Numbers and Strings

- [`getObjectValue(_:for:range:)`](getobjectvalue(__for_range_)~aa96df.md) — Returns by reference a cell-content object after creating it from a range of characters in a given string.
- [`number(from:)`](number(from_)~2c5e2c.md) — Returns an [`NSNumber`](../nsnumber.md) object created by parsing a given string.
- [`localizedString(from:number:)`](localizedstring(from_number_)~9e858e.md) — Returns a localized number string with the specified style.
