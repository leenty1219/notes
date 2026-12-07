---
title: "format(_:)"
path: /documentation/foundation/formatstyle/format(_:)
url: https://developer.apple.com/documentation/foundation/formatstyle/format(_:)
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# format(_:)

*Instance Method*

Formats a value, using this style.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
func format(_ value: Self.FormatInput) -> Self.FormatOutput
```

## Parameters

- `value`: The value to format.

## Return Value

A representation of `value`, in the [`FormatOutput`](formatoutput.md) type, formatted according to the style’s configuration.

## Discussion

Use this method when you want to create a single style instance, and then use it to format multiple values.
