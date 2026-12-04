---
title: "formatDescription"
path: /documentation/avfoundation/avcaptureinput/port/formatdescription
url: https://developer.apple.com/documentation/avfoundation/avcaptureinput/port/formatdescription
kind: property
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+"
---

# formatDescription

*Instance Property*

A description of the port format.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+

```swift
var formatDescription: CMFormatDescription? { get }
```

## Discussion

A format description object describes the format of the media the port currently provides. To observe changes to a port’s format, observe notifications of type [`formatDescriptionDidChangeNotification`](formatdescriptiondidchangenotification.md).

## See Also

### Inspecting an input port

- [`isEnabled`](isenabled.md) — A Boolean value that indicates whether the port is in an enabled state.
- [`mediaType`](mediatype.md) — The media type of the port.
- [`sourceDeviceType`](sourcedevicetype.md) — The device type of the source camera that provides data to the port.
- [`sourceDevicePosition`](sourcedeviceposition.md) — The position of the source device providing input through this port.
- [`clock`](clock.md) — An object that represents the capture device’s clock.
