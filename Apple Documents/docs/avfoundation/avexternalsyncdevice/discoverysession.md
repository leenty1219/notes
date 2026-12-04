---
title: "AVExternalSyncDevice.DiscoverySession"
path: /documentation/avfoundation/avexternalsyncdevice/discoverysession
url: https://developer.apple.com/documentation/avfoundation/avexternalsyncdevice/discoverysession
kind: class
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+"
---

# AVExternalSyncDevice.DiscoverySession

*Class*

A means of discovering and monitoring connection / disconnection of external sync devices to the host.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+

```swift
class DiscoverySession
```

## Overview

[`AVExternalSyncDevice.DiscoverySession`](discoverysession.md) is a singleton that lists the external sync devices connected to the host. The client is expected to key-value observe the [`devices`](discoverysession/devices.md) property for changes to the external sync devices list.

## Topics

### Accessing the shared instance

- [`shared`](discoverysession/shared.md) — The singleton instance of the external sync source device discovery session.
- [`isSupported`](discoverysession/issupported.md) — Whether external sync devices are supported by this device.

### Finding devices

- [`devices`](discoverysession/devices.md) — An array of external sync devices connected to this host.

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

### External synchronization

- [`AVExternalSyncDevice`](../avexternalsyncdevice.md) — An external sync device connected to a host device that can be used to drive the timing of an internal component, such as a camera sensor.
- [`AVExternalSyncDeviceDelegate`](../avexternalsyncdevicedelegate.md) — Defines an interface for delegates of [`AVCaptureDeviceInput`](../avcapturedeviceinput.md) to respond to events that occur when connecting, calibrating, and disconnecting external sync devices.
- [`AVExternalSyncDeviceStatus`](../avexternalsyncdevicestatus.md) — Connection state of an external sync device
