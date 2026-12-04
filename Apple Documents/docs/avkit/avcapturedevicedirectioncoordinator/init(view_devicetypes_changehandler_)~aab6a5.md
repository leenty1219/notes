---
title: "init(view:deviceTypes:changeHandler:)"
path: /documentation/avkit/avcapturedevicedirectioncoordinator/init(view:devicetypes:changehandler:)
url: https://developer.apple.com/documentation/avkit/avcapturedevicedirectioncoordinator/init(view:devicetypes:changehandler:)
kind: init
module: AVKit
platforms: "iOS 27.1+, iPadOS 27.1+, Mac Catalyst 27.1+"
---

# init(view:deviceTypes:changeHandler:)

*Initializer*

Creates a coordinator that reports the direction cameras face in relation to the specified view.

**Availability:** iOS 27.1+, iPadOS 27.1+, Mac Catalyst 27.1+

```swift
init(view: UIView, deviceTypes: [AVCaptureDevice.DeviceType], changeHandler: ((AVCaptureDeviceDirectionMap) -> Void)? = nil)
```

## Parameters

- `view`: The view that camera directions are relative to.
- `deviceTypes`: The device types the coordinator considers. It reports no other cameras.
- `changeHandler`: A callback the coordinator invokes on the main actor soon after you create it, and again each time a camera changes direction. It receives an [`AVCaptureDeviceDirectionMap`](../avcapturedevicedirectionmap.md) that groups the cameras by the direction they now face. Pass `nil` to read [`deviceDirections`](devicedirections.md) yourself instead of receiving updates. A coordinator keeps the handler it’s created with, so create a new coordinator to change it.

## Discussion

> **Note**
>
> Initialize the coordinator only on the main actor.
