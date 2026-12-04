---
title: "string(from:)"
path: /documentation/foundation/iso8601dateformatter/string(from:)
url: https://developer.apple.com/documentation/foundation/iso8601dateformatter/string(from:)
kind: method
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# string(from:)

*Instance Method*

Creates and returns an ISO 8601 formatted string representation of the specified date.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
func string(from date: Date) -> String
```

## Parameters

- `date`: The date to be represented.

## Return Value

A user-readable string representing the date.

## See Also

### Converting ISO 8601 Dates

- [`date(from:)`](date(from_)~6375df.md) — Creates and returns a date object from the specified ISO 8601 formatted string representation.
- [`string(from:timeZone:formatOptions:)`](string(from_timezone_formatoptions_)~04d5ff.md) — Creates a representation of the specified date with a given time zone and format options.
