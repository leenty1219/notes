---
title: "format(_:)"
path: /documentation/foundation/measurement/formatstyle/format(_:)
url: https://developer.apple.com/documentation/foundation/measurement/formatstyle/format(_:)
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# format(_:)

*Instance Method*

Creates a string representation of a measurement.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
func format(_ measurement: Measurement<UnitType>) -> String
```

## Parameters

- `measurement`: The measurement value to format.

## Return Value

A formatted representation of `measurement`, using the properties of this style.
