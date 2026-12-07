---
title: "AVContinuityDevice"
path: /documentation/avfoundation/avcontinuitydevice
url: https://developer.apple.com/documentation/avfoundation/avcontinuitydevice
kind: class
module: AVFoundation
platforms: "tvOS 17.0+"
---

# AVContinuityDevice

*Class*

A class that represents a physical iOS device that’s nearby and can provide access to its cameras and microphones.

**Availability:** tvOS 17.0+

```swift
class AVContinuityDevice
```

## Overview

Each continuity device instance represents another iOS device that’s nearby. Your app can access the other device’s cameras and microphones with its [`videoDevices`](avcontinuitydevice/videodevices.md) and [`audioSessionInputs`](avcontinuitydevice/audiosessioninputs.md) properties, respectively.

## Topics

### Checking a continuity device’s availability

- [`isConnected`](avcontinuitydevice/isconnected.md) — A Boolean value that indicates whether you can use the continuity device because it’s connected to the system.

### Retrieving video devices from a continuity device

- [`videoDevices`](avcontinuitydevice/videodevices.md) — An array of the continuity device’s video-capture devices available to your app.

### Retrieving audio ports from a continuity device

- [`audioSessionInputs`](avcontinuitydevice/audiosessioninputs.md) — An array of the continuity device’s audio session port descriptions that’s available to your app.

### Identifying a continuity device

- [`connectionID`](avcontinuitydevice/connectionid.md) — A universally unique value that identifies a specific continuity device.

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

### Capture devices

- [Choosing a capture device](choosing-a-capture-device.md) — Select the front or back camera, or use advanced features like the TrueDepth camera or dual camera.
- [Adopting smart framing in your camera app](adopting-smart-framing-in-your-camera-app.md) — Capture the optimal shot by providing automatic framing recommendations.
- [Supporting device rotation in your camera app](supporting-device-rotation-in-your-camera-app.md) — Keep your camera preview and captured photos and video upright by applying the angles a rotation coordinator reports.
- [`AVCaptureDevice`](avcapturedevice.md) — An object that represents a hardware or virtual capture device like a camera or microphone.
- [`AVCaptureDeviceInput`](avcapturedeviceinput.md) — An object that provides media input from a capture device to a capture session.
- [`AVExternalStorageDevice`](avexternalstoragedevice.md) — Represents a physical external storage device that stores media assets.
- [`AVExternalStorageDeviceDiscoverySession`](avexternalstoragedevicediscoverysession.md) — Informs your app when the external storage devices connect to and disconnect from the system.
