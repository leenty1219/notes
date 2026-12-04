---
title: "localizedString(from:unitsStyle:)"
path: /documentation/foundation/datecomponentsformatter/localizedstring(from:unitsstyle:)
url: https://developer.apple.com/documentation/foundation/datecomponentsformatter/localizedstring(from:unitsstyle:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# localizedString(from:unitsStyle:)

*Type Method*

Returns a localized string based on the specified date components and style option.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func localizedString(from components: DateComponents, unitsStyle: DateComponentsFormatter.UnitsStyle) -> String?
```

## Parameters

- `components`: The value to format.
- `unitsStyle`: The style for the resulting units. Use this parameter to specify whether you want to the resulting string to use an abbreviated or more spelled out format.

## Return Value

A string containing the localized date and time information.

## Discussion

Use this convenience method to format a string using the default formatter values, with the exception of the `unitsStyle` value.

## See Also

### Formatting Values

- [`string(from:)`](string(from_)-9exxn~40f9c3.md) — Returns a formatted string based on the specified date component information.
- [`string(for:)`](string(for_)~5fe107.md) — Returns a formatted string based on the date information in the specified object.
- [`string(from:to:)`](string(from_to_)~137aa7.md) — Returns a formatted string based on the time difference between two dates.
- [`string(from:)`](string(from_)-7sj4j~e10833.md) — Returns a formatted string based on the specified number of seconds.
