---
title: "default(for:)"
path: /documentation/avfoundation/avcapturedevice/default(for:)
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/default(for:)
kind: method
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+, visionOS 2.1+"
---

# default(for:)

*Type Method*

Returns the default device that captures the specified media type.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+, visionOS 2.1+

```swift
class func `default`(for mediaType: AVMediaType) -> AVCaptureDevice?
```

## Parameters

- `mediaType`: A media type for the device.

## Return Value

The default device, or `nil` if no device with that media type exists.

## See Also

### Finding and monitoring devices

- [`AVCaptureDevice.DiscoverySession`](discoverysession.md) — An object that finds capture devices that match specific search criteria.
- [`default(_:for:position:)`](default(__for_position_)~a37cce.md) — Returns the default device for the specified device type, media type, and position.
- [`init(uniqueID:)`](init(uniqueid_)~1bb9f7.md) — Creates an object that represents a device with the specified identifier.
- [`wasConnectedNotification`](wasconnectednotification.md) — A notification the system posts when a new capture device becomes available.
- [`wasDisconnectedNotification`](wasdisconnectednotification.md) — A notification the system posts when an existing device becomes unavailable.
- [`devices(for:)`](devices(for_)~4634bd.md) — Returns devices capable of capturing media of the specified type. *(deprecated)*
- [`devices()`](devices().md) — Returns all available capture devices on the system. *(deprecated)*
