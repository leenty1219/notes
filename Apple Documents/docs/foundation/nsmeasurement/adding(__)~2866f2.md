---
title: "adding(_:)"
path: /documentation/foundation/nsmeasurement/adding(_:)
url: https://developer.apple.com/documentation/foundation/nsmeasurement/adding(_:)
kind: method
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# adding(_:)

*Instance Method*

Returns a new measurement by adding the receiver to the specified measurement.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
func adding(_ measurement: Measurement<Unit>) -> Measurement<Unit>
```

## Parameters

- `measurement`: The measurement to be added.

## Return Value

A new measurement with a value equal to the receiver’s value plus the value of the specified measurement converted into the unit of the receiver.

## Discussion

This method raises an [`invalidArgumentException`](../nsexceptionname/invalidargumentexception.md) if the receiver cannot be converted to unit.

You can use the [`canBeConverted(to:)`](canbeconverted(to_)~0a3eff.md) method, passing the unit of the specified measurement, to determine whether a measurement can be converted to a particular unit before calling this method.

## See Also

### Operating on Measurements

- [`subtracting(_:)`](subtracting(__)~16d7a3.md) — Returns a new measurement by subtracting the specified measurement from the receiver.
