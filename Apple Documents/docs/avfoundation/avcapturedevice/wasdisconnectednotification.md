---
title: "wasDisconnectedNotification"
path: /documentation/avfoundation/avcapturedevice/wasdisconnectednotification
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/wasdisconnectednotification
kind: property
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+, visionOS 2.1+"
---

# wasDisconnectedNotification

*Type Property*

A notification the system posts when an existing device becomes unavailable.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+, visionOS 2.1+

```swift
class let wasDisconnectedNotification: NSNotification.Name
```

## Discussion

The notification’s [`object`](../../foundation/notification/object.md) property contains the capture device that disconnected.

## See Also

### Finding and monitoring devices

- [`AVCaptureDevice.DiscoverySession`](discoverysession.md) — An object that finds capture devices that match specific search criteria.
- [`default(_:for:position:)`](default(__for_position_)~a37cce.md) — Returns the default device for the specified device type, media type, and position.
- [`default(for:)`](default(for_)~2213f8.md) — Returns the default device that captures the specified media type.
- [`init(uniqueID:)`](init(uniqueid_)~1bb9f7.md) — Creates an object that represents a device with the specified identifier.
- [`wasConnectedNotification`](wasconnectednotification.md) — A notification the system posts when a new capture device becomes available.
- [`devices(for:)`](devices(for_)~4634bd.md) — Returns devices capable of capturing media of the specified type. *(deprecated)*
- [`devices()`](devices().md) — Returns all available capture devices on the system. *(deprecated)*
