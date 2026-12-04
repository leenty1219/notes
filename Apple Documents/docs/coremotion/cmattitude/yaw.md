---
title: "yaw"
path: /documentation/coremotion/cmattitude/yaw
url: https://developer.apple.com/documentation/coremotion/cmattitude/yaw
kind: property
module: Core Motion
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 2.0+"
---

# yaw

*Instance Property*

The yaw of the device, in radians.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 2.0+

```swift
var yaw: Double { get }
```

## Mentioned in

- [Getting processed device-motion data](../getting-processed-device-motion-data.md)

## Discussion

A yaw is a rotation around an axis that runs vertically through the device. It is perpendicular to the body of the device, with its origin at the center of gravity and directed toward the bottom of the device.

## See Also

### Getting a Mathematical Representation of Attitude as Euler Angles

- [`roll`](roll.md) — The roll of the device, in radians.
- [`pitch`](pitch.md) — The pitch of the device, in radians.
