---
title: "x"
path: /documentation/corelocation/clheading/x
url: https://developer.apple.com/documentation/corelocation/clheading/x
kind: property
module: Core Location
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.7+, watchOS 2.0+"
---

# x

*Instance Property*

The geomagnetic data (measured in microteslas) for the x-axis.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.7+, watchOS 2.0+

```swift
var x: CLHeadingComponentValue { get }
```

## Discussion

This value represents the x-axis deviation from the magnetic field lines being tracked by the device.

## See Also

### Getting the raw heading data

- [`y`](y.md) — The geomagnetic data (measured in microteslas) for the y-axis.
- [`z`](z.md) — The geomagnetic data (measured in microteslas) for the z-axis.
- [`CLHeadingComponentValue`](../clheadingcomponentvalue.md) — A type used to report magnetic differences reported by the onboard hardware.
