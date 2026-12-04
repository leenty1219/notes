---
title: "string(from:)"
path: /documentation/foundation/datecomponentsformatter/string(from:)-9exxn
url: https://developer.apple.com/documentation/foundation/datecomponentsformatter/string(from:)-9exxn
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# string(from:)

*Instance Method*

Returns a formatted string based on the specified date component information.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func string(from components: DateComponents) -> String?
```

## Parameters

- `components`: A date components object containing the date and time information to format. The [`allowedUnits`](allowedunits.md) property determines which date components are actually used to generate the string. All other date components are ignored. This parameter must not be `nil`.

## Return Value

A formatted string representing the specified date information.

## Discussion

Use this method to format date information that is already broken down into the component day and time values.

## See Also

### Formatting Values

- [`string(for:)`](string(for_)~5fe107.md) — Returns a formatted string based on the date information in the specified object.
- [`string(from:to:)`](string(from_to_)~137aa7.md) — Returns a formatted string based on the time difference between two dates.
- [`string(from:)`](string(from_)-7sj4j~e10833.md) — Returns a formatted string based on the specified number of seconds.
- [`localizedString(from:unitsStyle:)`](localizedstring(from_unitsstyle_)~2bb682.md) — Returns a localized string based on the specified date components and style option.
