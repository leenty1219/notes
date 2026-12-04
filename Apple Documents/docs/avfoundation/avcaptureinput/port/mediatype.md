---
title: "mediaType"
path: /documentation/avfoundation/avcaptureinput/port/mediatype
url: https://developer.apple.com/documentation/avfoundation/avcaptureinput/port/mediatype
kind: property
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+"
---

# mediaType

*Instance Property*

The media type of the port.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+

```swift
var mediaType: AVMediaType { get }
```

## See Also

### Inspecting an input port

- [`isEnabled`](isenabled.md) — A Boolean value that indicates whether the port is in an enabled state.
- [`formatDescription`](formatdescription.md) — A description of the port format.
- [`sourceDeviceType`](sourcedevicetype.md) — The device type of the source camera that provides data to the port.
- [`sourceDevicePosition`](sourcedeviceposition.md) — The position of the source device providing input through this port.
- [`clock`](clock.md) — An object that represents the capture device’s clock.
