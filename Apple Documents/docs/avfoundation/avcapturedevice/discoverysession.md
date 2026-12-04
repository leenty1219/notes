---
title: "AVCaptureDevice.DiscoverySession"
path: /documentation/avfoundation/avcapturedevice/discoverysession
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/discoverysession
kind: class
module: AVFoundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 17.0+, visionOS 2.1+"
---

# AVCaptureDevice.DiscoverySession

*Class*

An object that finds capture devices that match specific search criteria.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 17.0+, visionOS 2.1+

```swift
class DiscoverySession
```

## Mentioned in

- [Choosing a capture device](../choosing-a-capture-device.md)
- [Adopting smart framing in your camera app](../adopting-smart-framing-in-your-camera-app.md)

## Overview

After creating a device discovery session, query its [`devices`](discoverysession/devices.md) property to find a device to use for capture. You can also key-value observe this property to monitor changes to the list of available devices.

## Topics

### Creating a session

- [`init(deviceTypes:mediaType:position:)`](discoverysession/init(devicetypes_mediatype_position_)~b3a468.md) — Creates a discovery session that finds devices that match the specified criteria.

### Finding devices

- [`devices`](discoverysession/devices.md) — A list of devices that match the search criteria of the discovery session.
- [`supportedMultiCamDeviceSets`](discoverysession/supportedmulticamdevicesets.md) — Sets of capture devices that you can use simultaneously in a multi-camera session.

## Relationships

### Inherits From

- [`NSObject`](../../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Finding and monitoring devices

- [`default(_:for:position:)`](default(__for_position_)~a37cce.md) — Returns the default device for the specified device type, media type, and position.
- [`default(for:)`](default(for_)~2213f8.md) — Returns the default device that captures the specified media type.
- [`init(uniqueID:)`](init(uniqueid_)~1bb9f7.md) — Creates an object that represents a device with the specified identifier.
- [`wasConnectedNotification`](wasconnectednotification.md) — A notification the system posts when a new capture device becomes available.
- [`wasDisconnectedNotification`](wasdisconnectednotification.md) — A notification the system posts when an existing device becomes unavailable.
- [`devices(for:)`](devices(for_)~4634bd.md) — Returns devices capable of capturing media of the specified type. *(deprecated)*
- [`devices()`](devices().md) — Returns all available capture devices on the system. *(deprecated)*
