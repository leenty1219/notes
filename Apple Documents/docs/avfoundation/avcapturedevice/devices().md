---
title: "devices()"
path: /documentation/avfoundation/avcapturedevice/devices()
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/devices()
kind: method
module: AVFoundation
platforms: "iOS 4.0+ (deprecated 10.0), iPadOS 4.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.7+ (deprecated 10.15)"
---

# devices()

*Type Method*

Returns all available capture devices on the system.

**Availability:** iOS 4.0+ (deprecated 10.0), iPadOS 4.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.7+ (deprecated 10.15)

```swift
class func devices() -> [AVCaptureDevice]
```

## Return Value

An array of available devices.

## See Also

### Finding and monitoring devices

- [`AVCaptureDevice.DiscoverySession`](discoverysession.md) — An object that finds capture devices that match specific search criteria.
- [`default(_:for:position:)`](default(__for_position_)~a37cce.md) — Returns the default device for the specified device type, media type, and position.
- [`default(for:)`](default(for_)~2213f8.md) — Returns the default device that captures the specified media type.
- [`init(uniqueID:)`](init(uniqueid_)~1bb9f7.md) — Creates an object that represents a device with the specified identifier.
- [`wasConnectedNotification`](wasconnectednotification.md) — A notification the system posts when a new capture device becomes available.
- [`wasDisconnectedNotification`](wasdisconnectednotification.md) — A notification the system posts when an existing device becomes unavailable.
- [`devices(for:)`](devices(for_)~4634bd.md) — Returns devices capable of capturing media of the specified type. *(deprecated)*
