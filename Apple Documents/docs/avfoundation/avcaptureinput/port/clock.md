---
title: "clock"
path: /documentation/avfoundation/avcaptureinput/port/clock
url: https://developer.apple.com/documentation/avfoundation/avcaptureinput/port/clock
kind: property
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 14.0+, macOS 10.9+, tvOS 17.0+"
---

# clock

*Instance Property*

An object that represents the capture device’s clock.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 14.0+, macOS 10.9+, tvOS 17.0+

```swift
var clock: CMClock? { get }
```

## Discussion

The value of this property is readonly and may not reflect the actual clock in the capture device.

## See Also

### Inspecting an input port

- [`isEnabled`](isenabled.md) — A Boolean value that indicates whether the port is in an enabled state.
- [`mediaType`](mediatype.md) — The media type of the port.
- [`formatDescription`](formatdescription.md) — A description of the port format.
- [`sourceDeviceType`](sourcedevicetype.md) — The device type of the source camera that provides data to the port.
- [`sourceDevicePosition`](sourcedeviceposition.md) — The position of the source device providing input through this port.
