---
title: "z"
path: /documentation/corelocation/clheading/z
url: https://developer.apple.com/documentation/corelocation/clheading/z
kind: property
module: Core Location
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.7+, watchOS 2.0+"
---

# z

*Instance Property*

The geomagnetic data (measured in microteslas) for the z-axis.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.7+, watchOS 2.0+

```swift
var z: CLHeadingComponentValue { get }
```

## Discussion

This value represents the z-axis deviation from the magnetic field lines being tracked by the device.

## See Also

### Getting the raw heading data

- [`x`](x.md) — The geomagnetic data (measured in microteslas) for the x-axis.
- [`y`](y.md) — The geomagnetic data (measured in microteslas) for the y-axis.
- [`CLHeadingComponentValue`](../clheadingcomponentvalue.md) — A type used to report magnetic differences reported by the onboard hardware.
