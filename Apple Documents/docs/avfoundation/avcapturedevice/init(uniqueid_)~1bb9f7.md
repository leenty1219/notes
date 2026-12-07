---
title: "init(uniqueID:)"
path: /documentation/avfoundation/avcapturedevice/init(uniqueid:)
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/init(uniqueid:)
kind: init
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+, visionOS 2.1+"
---

# init(uniqueID:)

*Initializer*

Creates an object that represents a device with the specified identifier.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+, visionOS 2.1+

```swift
init?(uniqueID deviceUniqueID: String)
```

## Parameters

- `deviceUniqueID`: An identifier that uniquely identifies the device.

## Return Value

A capture device, or `nil` if no device with the specified identifier exists.

## Discussion

Every capture device has a unique identifier that persists on a system across device connections, app restarts, and reboots of the system itself.

## See Also

### Finding and monitoring devices

- [`AVCaptureDevice.DiscoverySession`](discoverysession.md) — An object that finds capture devices that match specific search criteria.
- [`default(_:for:position:)`](default(__for_position_)~a37cce.md) — Returns the default device for the specified device type, media type, and position.
- [`default(for:)`](default(for_)~2213f8.md) — Returns the default device that captures the specified media type.
- [`wasConnectedNotification`](wasconnectednotification.md) — A notification the system posts when a new capture device becomes available.
- [`wasDisconnectedNotification`](wasdisconnectednotification.md) — A notification the system posts when an existing device becomes unavailable.
- [`devices(for:)`](devices(for_)~4634bd.md) — Returns devices capable of capturing media of the specified type. *(deprecated)*
- [`devices()`](devices().md) — Returns all available capture devices on the system. *(deprecated)*
