---
title: "AVExternalStorageDeviceDiscoverySession"
path: /documentation/avfoundation/avexternalstoragedevicediscoverysession
url: https://developer.apple.com/documentation/avfoundation/avexternalstoragedevicediscoverysession
kind: class
module: AVFoundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+"
---

# AVExternalStorageDeviceDiscoverySession

*Class*

Informs your app when the external storage devices connect to and disconnect from the system.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+

```swift
class AVExternalStorageDeviceDiscoverySession
```

## Topics

### Checking for session support on a device

- [`isSupported`](avexternalstoragedevicediscoverysession/issupported.md) — A Boolean value that indicates whether the system supports external storage devices.

### Retrieving the shared device discovery session instance

- [`shared`](avexternalstoragedevicediscoverysession/shared.md) — The system’s singleton device discovery session instance.

### Monitoring for storage device updates

- [`externalStorageDevices`](avexternalstoragedevicediscoverysession/externalstoragedevices.md) — An array of external storage devices the session updates as individual devices connect or disconnect from the system.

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
- [`AVContinuityDevice`](avcontinuitydevice.md) — A class that represents a physical iOS device that’s nearby and can provide access to its cameras and microphones.
- [`AVExternalStorageDevice`](avexternalstoragedevice.md) — Represents a physical external storage device that stores media assets.
