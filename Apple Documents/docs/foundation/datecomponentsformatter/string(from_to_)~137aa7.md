---
title: "string(from:to:)"
path: /documentation/foundation/datecomponentsformatter/string(from:to:)
url: https://developer.apple.com/documentation/foundation/datecomponentsformatter/string(from:to:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# string(from:to:)

*Instance Method*

Returns a formatted string based on the time difference between two dates.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func string(from startDate: Date, to endDate: Date) -> String?
```

## Parameters

- `startDate`: The start time. This parameter must not be `nil`.
- `endDate`: The end time. This parameter must not be `nil`.

## Return Value

A formatted string representing the specified time information.

## Discussion

This method calculates the elapsed time between the `startDate` and `endDate` values and uses that information to generate the string. For example, if there is exactly one hour and ten minutes difference between the start and end dates, generating an abbreviated string would result in a string of “1h 10m”.

## See Also

### Formatting Values

- [`string(from:)`](string(from_)-9exxn~40f9c3.md) — Returns a formatted string based on the specified date component information.
- [`string(for:)`](string(for_)~5fe107.md) — Returns a formatted string based on the date information in the specified object.
- [`string(from:)`](string(from_)-7sj4j~e10833.md) — Returns a formatted string based on the specified number of seconds.
- [`localizedString(from:unitsStyle:)`](localizedstring(from_unitsstyle_)~2bb682.md) — Returns a localized string based on the specified date components and style option.
