---
title: "deviceDirections"
path: /documentation/avkit/avcapturedevicedirectioncoordinator/devicedirections
url: https://developer.apple.com/documentation/avkit/avcapturedevicedirectioncoordinator/devicedirections
kind: property
module: AVKit
platforms: "iOS 27.1+, iPadOS 27.1+, Mac Catalyst 27.1+"
---

# deviceDirections

*Instance Property*

The current direction of each camera the coordinator monitors, in relation to its view.

**Availability:** iOS 27.1+, iPadOS 27.1+, Mac Catalyst 27.1+

```swift
var deviceDirections: AVCaptureDeviceDirectionMap { get }
```

## Mentioned in

- [Choosing a camera by the direction it faces](../choosing-a-camera-by-the-direction-it-faces.md)

## Discussion

The map groups the device types you passed at initialization by the direction they face. One array holds the devices that face the same direction as the view, and the other holds the devices that face away from it. Reading this property gives you the state at that moment. The change handler reports later changes.

> **Note**
>
> This property is an empty [`AVCaptureDeviceDirectionMap`](../avcapturedevicedirectionmap.md) until the coordinator calls its change handler for the first time. Treat that first callback, rather than initialization, as the point at which you know the directions.
