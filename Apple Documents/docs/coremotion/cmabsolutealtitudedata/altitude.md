---
title: "altitude"
path: /documentation/coremotion/cmabsolutealtitudedata/altitude
url: https://developer.apple.com/documentation/coremotion/cmabsolutealtitudedata/altitude
kind: property
module: Core Motion
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# altitude

*Instance Property*

The absolute altitude of the device relative to sea level, measured in meters.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
var altitude: Double { get }
```

## Discussion

This value can be positive or negative.

## See Also

### Accessing Altitude Data

- [`accuracy`](accuracy.md) — The estimated uncertainty of the altimeter in meters, based on one standard deviation.
- [`precision`](precision.md) — The recommended resolution for the altitude, in meters.
