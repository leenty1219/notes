---
title: "string(from:)"
path: /documentation/foundation/datecomponentsformatter/string(from:)-7sj4j
url: https://developer.apple.com/documentation/foundation/datecomponentsformatter/string(from:)-7sj4j
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# string(from:)

*Instance Method*

Returns a formatted string based on the specified number of seconds.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func string(from ti: TimeInterval) -> String?
```

## Parameters

- `ti`: The time interval, measured in seconds. The value must be a finite number. Negative numbers are treated as positive numbers when creating the string.

## Return Value

A formatted string representing the specified time interval.

## Discussion

This method formats the specified number of seconds into the appropriate units. For example, if the formatter allows the display of minutes and seconds, creating an abbreviated string for the value 70 seconds results in the string “1m 10s”.

## See Also

### Formatting Values

- [`string(from:)`](string(from_)-9exxn~40f9c3.md) — Returns a formatted string based on the specified date component information.
- [`string(for:)`](string(for_)~5fe107.md) — Returns a formatted string based on the date information in the specified object.
- [`string(from:to:)`](string(from_to_)~137aa7.md) — Returns a formatted string based on the time difference between two dates.
- [`localizedString(from:unitsStyle:)`](localizedstring(from_unitsstyle_)~2bb682.md) — Returns a localized string based on the specified date components and style option.
