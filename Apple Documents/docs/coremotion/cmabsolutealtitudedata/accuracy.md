---
title: "accuracy"
path: /documentation/coremotion/cmabsolutealtitudedata/accuracy
url: https://developer.apple.com/documentation/coremotion/cmabsolutealtitudedata/accuracy
kind: property
module: Core Motion
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# accuracy

*Instance Property*

The estimated uncertainty of the altimeter in meters, based on one standard deviation.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
var accuracy: Double { get }
```

## See Also

### Accessing Altitude Data

- [`altitude`](altitude.md) — The absolute altitude of the device relative to sea level, measured in meters.
- [`precision`](precision.md) — The recommended resolution for the altitude, in meters.
