---
title: "convertScale(_:method:)"
path: /documentation/coremedia/cmtime/convertscale(_:method:)
url: https://developer.apple.com/documentation/coremedia/cmtime/convertscale(_:method:)
kind: method
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 4.0+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# convertScale(_:method:)

*Instance Method*

Converts the source time to a new timescale using the specified rounding method.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 4.0+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func convertScale(_ newTimescale: Int32, method: CMTimeRoundingMethod) -> CMTime
```

## Parameters

- `newTimescale`: The timescale to use for the converted time.
- `method`: The rounding method to apply.

## Return Value

A converted time value.

## See Also

### Changing the Timescale

- [`CMTimeRoundingMethod`](../cmtimeroundingmethod.md) — An enumeration of rounding methods to use when performing time calculations.
