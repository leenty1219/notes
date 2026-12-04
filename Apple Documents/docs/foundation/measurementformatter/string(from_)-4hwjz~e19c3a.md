---
title: "string(from:)"
path: /documentation/foundation/measurementformatter/string(from:)-4hwjz
url: https://developer.apple.com/documentation/foundation/measurementformatter/string(from:)-4hwjz
kind: method
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# string(from:)

*Instance Method*

Creates and returns a localized string representation of the provided unit of measure.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
func string(from unit: Unit) -> String
```

## Parameters

- `unit`: The unit of measure to be represented.

## Return Value

A user-readable string that represents the unit of measure. If the unit cannot be localized, the unit’s [`symbol`](../unit/symbol.md) value is used.

## See Also

### Converting Measurements

- [`string(from:)`](string(from_)-wt9y~9c109a.md) — Creates and returns a localized string representation of the provided measurement.
- [`string(from:)`](string(from_)-6rcb1~d0bc18.md) — Creates and returns a localized string representation of the provided measurement.
