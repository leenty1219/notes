---
title: "userAcceleration"
path: /documentation/coremotion/cmdevicemotion/useracceleration
url: https://developer.apple.com/documentation/coremotion/cmdevicemotion/useracceleration
kind: property
module: Core Motion
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 2.0+"
---

# userAcceleration

*Instance Property*

The acceleration that the user is giving to the device.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 2.0+

```swift
var userAcceleration: CMAcceleration { get }
```

## Discussion

The total acceleration of the device is equal to [`gravity`](gravity.md) plus the acceleration the user imparts to the device.

## See Also

### Getting Acceleration Data

- [`gravity`](gravity.md) — The gravity acceleration vector expressed in the device’s reference frame.
