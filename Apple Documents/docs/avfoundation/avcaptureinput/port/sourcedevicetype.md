---
title: "sourceDeviceType"
path: /documentation/avfoundation/avcaptureinput/port/sourcedevicetype
url: https://developer.apple.com/documentation/avfoundation/avcaptureinput/port/sourcedevicetype
kind: property
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# sourceDeviceType

*Instance Property*

The device type of the source camera that provides data to the port.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
var sourceDeviceType: AVCaptureDevice.DeviceType? { get }
```

## Discussion

All ports contained in an input’s [`ports`](../ports.md) property have the same source device type, which each equal to the [`deviceType`](../../avcapturedevice/devicetype-swift.property.md) property of the input’s device.

When working with virtual devices such as the [`builtInDualCamera`](../../avcapturedevice/devicetype-swift.struct/builtindualcamera.md) in an [`AVCaptureMultiCamSession`](../../avcapturemulticamsession.md), it’s possible to stream media from the virtual device’s constituent device streams by discovering and connecting hidden ports. In the case of the [`builtInDualCamera`](../../avcapturedevice/devicetype-swift.struct/builtindualcamera.md), its constituent devices are the wide-angle and telephoto cameras.

By calling [`ports(for:sourceDeviceType:sourceDevicePosition:)`](../../avcapturedeviceinput/ports(for_sourcedevicetype_sourcedeviceposition_)~ea5d45.md):, you may discover ports originating from one or more of the virtual device’s constituent devices and then make connections using those ports. Constituent device ports are never present in their owning virtual device input’s ports array.

## See Also

### Inspecting an input port

- [`isEnabled`](isenabled.md) — A Boolean value that indicates whether the port is in an enabled state.
- [`mediaType`](mediatype.md) — The media type of the port.
- [`formatDescription`](formatdescription.md) — A description of the port format.
- [`sourceDevicePosition`](sourcedeviceposition.md) — The position of the source device providing input through this port.
- [`clock`](clock.md) — An object that represents the capture device’s clock.
