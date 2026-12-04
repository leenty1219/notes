---
title: "date(from:)"
path: /documentation/foundation/iso8601dateformatter/date(from:)
url: https://developer.apple.com/documentation/foundation/iso8601dateformatter/date(from:)
kind: method
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# date(from:)

*Instance Method*

Creates and returns a date object from the specified ISO 8601 formatted string representation.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
func date(from string: String) -> Date?
```

## Parameters

- `string`: The ISO 8601 formatted string representation of a date.

## Return Value

A date object, or `nil` if no valid date was found.

## See Also

### Converting ISO 8601 Dates

- [`string(from:)`](string(from_)~d8553b.md) — Creates and returns an ISO 8601 formatted string representation of the specified date.
- [`string(from:timeZone:formatOptions:)`](string(from_timezone_formatoptions_)~04d5ff.md) — Creates a representation of the specified date with a given time zone and format options.
