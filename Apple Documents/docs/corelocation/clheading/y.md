---
title: "y"
path: /documentation/corelocation/clheading/y
url: https://developer.apple.com/documentation/corelocation/clheading/y
kind: property
module: Core Location
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.7+, watchOS 2.0+"
---

# y

*Instance Property*

The geomagnetic data (measured in microteslas) for the y-axis.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.7+, watchOS 2.0+

```swift
var y: CLHeadingComponentValue { get }
```

## Discussion

This value represents the y-axis deviation from the magnetic field lines being tracked by the device.

## See Also

### Getting the raw heading data

- [`x`](x.md) — The geomagnetic data (measured in microteslas) for the x-axis.
- [`z`](z.md) — The geomagnetic data (measured in microteslas) for the z-axis.
- [`CLHeadingComponentValue`](../clheadingcomponentvalue.md) — A type used to report magnetic differences reported by the onboard hardware.
