---
title: "parse(_:)"
path: /documentation/foundation/date/parsestrategy/parse(_:)
url: https://developer.apple.com/documentation/foundation/date/parsestrategy/parse(_:)
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# parse(_:)

*Instance Method*

Returns a `Date` of a given string interpreted using the current settings.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
func parse(_ value: String) throws -> Date
```

## Parameters

- `value`: A string representation of a date.

## Return Value

A `Date` represented by `value`.

## Discussion

> **Throws**
>
> Throws `NSFormattingError` if the string cannot be parsed.
