---
title: "hasYawAngle"
path: /documentation/avfoundation/avmetadatafaceobject/hasyawangle
url: https://developer.apple.com/documentation/avfoundation/avmetadatafaceobject/hasyawangle
kind: property
module: AVFoundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 14.0+, macOS 10.10+, tvOS 9.0+"
---

# hasYawAngle

*Instance Property*

A Boolean value indicating whether there is a valid yaw angle associated with the face.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 14.0+, macOS 10.10+, tvOS 9.0+

```swift
var hasYawAngle: Bool { get }
```

## Discussion

If the value of this property is [`false`](../../swift/false.md), the value in the [`yawAngle`](yawangle.md) property is invalid and must not be accessed.

## See Also

### Accessing the face detection data

- [`hasRollAngle`](hasrollangle.md) — A Boolean value indicating whether there is a valid roll angle associated with the face.
- [`rollAngle`](rollangle.md) — The roll angle of the face specified in degrees.
- [`yawAngle`](yawangle.md) — The yaw angle of the face specified in degrees.
