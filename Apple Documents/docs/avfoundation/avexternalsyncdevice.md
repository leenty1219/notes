---
title: "AVExternalSyncDevice"
path: /documentation/avfoundation/avexternalsyncdevice
url: https://developer.apple.com/documentation/avfoundation/avexternalsyncdevice
kind: class
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+"
---

# AVExternalSyncDevice

*Class*

An external sync device connected to a host device that can be used to drive the timing of an internal component, such as a camera sensor.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+

```swift
class AVExternalSyncDevice
```

## Overview

Each instance of [`AVExternalSyncDevice`](avexternalsyncdevice.md) corresponds to a physical external device that can drive an internal component, like a camera readout. You cannot create instances of [`AVExternalSyncDevice`](avexternalsyncdevice.md). Instead, you obtain an array of all currently available external sync devices using [`AVExternalSyncDevice.DiscoverySession`](avexternalsyncdevice/discoverysession.md).

## Topics

### Finding and monitoring devices

- [`AVExternalSyncDevice.DiscoverySession`](avexternalsyncdevice/discoverysession.md) — A means of discovering and monitoring connection / disconnection of external sync devices to the host.

### Inspecting a device

- [`clock`](avexternalsyncdevice/clock.md) — A clock representing the source of time from the external sync device.
- [`productID`](avexternalsyncdevice/productid.md) — The USB product identifier associated with the external sync device.
- [`signalCompensationDelay`](avexternalsyncdevice/signalcompensationdelay.md) — Delay to wait before starting the frame capture.
- [`status`](avexternalsyncdevice/status.md) — The status of the externally connected device.
- [`uuid`](avexternalsyncdevice/uuid.md) — A unique identifier for an external sync device.
- [`vendorID`](avexternalsyncdevice/vendorid.md) — The USB vendor identifier associated with the external sync device.

### Instance Properties

- [`isSignalCompensationDelaySupported`](avexternalsyncdevice/issignalcompensationdelaysupported.md) — Whether adjusting the signal compensation delay property is currently supported.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### External synchronization

- [`AVExternalSyncDeviceDelegate`](avexternalsyncdevicedelegate.md) — Defines an interface for delegates of [`AVCaptureDeviceInput`](avcapturedeviceinput.md) to respond to events that occur when connecting, calibrating, and disconnecting external sync devices.
- [`AVExternalSyncDeviceStatus`](avexternalsyncdevicestatus.md) — Connection state of an external sync device
- [`AVExternalSyncDevice.DiscoverySession`](avexternalsyncdevice/discoverysession.md) — A means of discovering and monitoring connection / disconnection of external sync devices to the host.
