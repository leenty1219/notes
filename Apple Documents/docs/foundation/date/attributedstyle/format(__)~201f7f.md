---
title: "format(_:)"
path: /documentation/foundation/date/attributedstyle/format(_:)
url: https://developer.apple.com/documentation/foundation/date/attributedstyle/format(_:)
kind: method
module: Foundation
platforms: "iOS 15.0+ (deprecated 18.0), iPadOS 15.0+ (deprecated 18.0), Mac Catalyst 15.0+ (deprecated 18.0), macOS 12.0+ (deprecated 15.0), tvOS 15.0+ (deprecated 18.0), visionOS 1.0+, watchOS 8.0+ (deprecated 11.0)"
---

# format(_:)

*Instance Method*

Creates a locale-aware attributed string representation from a date value.

**Availability:** iOS 15.0+ (deprecated 18.0), iPadOS 15.0+ (deprecated 18.0), Mac Catalyst 15.0+ (deprecated 18.0), macOS 12.0+ (deprecated 15.0), tvOS 15.0+ (deprecated 18.0), visionOS 1.0+, watchOS 8.0+ (deprecated 11.0)

```swift
func format(_ value: Date) -> AttributedString
```

## Parameters

- `value`: The date to format.

## Return Value

An attributed string representation of the date.

## Discussion

The [`Date.ISO8601FormatStyle`](../iso8601formatstyle.md) [`format(_:)`](../formatstyle/format(__)~201f7f.md) instance method generates an attributed string from the provided date. Once you create a style, you can use it to format dates multiple times.

For an example of formatting multiple dates into plain strings, see [`format(_:)`](../formatstyle/format(__)~201f7f.md).
