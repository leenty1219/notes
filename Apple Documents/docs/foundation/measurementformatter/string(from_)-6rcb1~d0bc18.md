---
title: "string(from:)"
path: /documentation/foundation/measurementformatter/string(from:)-6rcb1
url: https://developer.apple.com/documentation/foundation/measurementformatter/string(from:)-6rcb1
kind: method
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 10.0+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# string(from:)

*Instance Method*

Creates and returns a localized string representation of the provided measurement.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 10.0+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
func string<UnitType>(from measurement: Measurement<UnitType>) -> String where UnitType : Unit
```

## Parameters

- `measurement`: The measurement to be represented.

## Return Value

A user-readable string that represents the measurement.

## See Also

### Converting Measurements

- [`string(from:)`](string(from_)-wt9y~9c109a.md) — Creates and returns a localized string representation of the provided measurement.
- [`string(from:)`](string(from_)-4hwjz~e19c3a.md) — Creates and returns a localized string representation of the provided unit of measure.
