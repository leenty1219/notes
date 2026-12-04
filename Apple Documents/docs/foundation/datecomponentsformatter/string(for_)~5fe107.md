---
title: "string(for:)"
path: /documentation/foundation/datecomponentsformatter/string(for:)
url: https://developer.apple.com/documentation/foundation/datecomponentsformatter/string(for:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# string(for:)

*Instance Method*

Returns a formatted string based on the date information in the specified object.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func string(for obj: Any?) -> String?
```

## Parameters

- `obj`: An object containing the date and time information to format. The object in this parameter must be a [`NSDateComponents`](../nsdatecomponents.md) object; if it is not, the method raises an exception. This parameter must not be `nil`.

## Return Value

A formatted string representing the specified date information.

## Discussion

This method has the same behavior as the [`string(from:)`](string(from_)-9exxn~40f9c3.md) method.

## See Also

### Formatting Values

- [`string(from:)`](string(from_)-9exxn~40f9c3.md) — Returns a formatted string based on the specified date component information.
- [`string(from:to:)`](string(from_to_)~137aa7.md) — Returns a formatted string based on the time difference between two dates.
- [`string(from:)`](string(from_)-7sj4j~e10833.md) — Returns a formatted string based on the specified number of seconds.
- [`localizedString(from:unitsStyle:)`](localizedstring(from_unitsstyle_)~2bb682.md) — Returns a localized string based on the specified date components and style option.
