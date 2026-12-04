---
title: "AVExternalStorageDevice"
path: /documentation/avfoundation/avexternalstoragedevice
url: https://developer.apple.com/documentation/avfoundation/avexternalstoragedevice
kind: class
module: AVFoundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+"
---

# AVExternalStorageDevice

*Class*

Represents a physical external storage device that stores media assets.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+

```swift
class AVExternalStorageDevice
```

## Overview

Each storage device instance corresponds to a physical external storage device where the system can media assets. You can access all of the currently available external storage devices with the [`AVExternalStorageDeviceDiscoverySession`](avexternalstoragedevicediscoverysession.md) object’s [`externalStorageDevices`](avexternalstoragedevicediscoverysession/externalstoragedevices.md) property.

## Topics

### Checking permission to generate URLs

- [`authorizationStatus`](avexternalstoragedevice/authorizationstatus.md) — Your app’s authorization status for the external storage device.

### Requesting permission to generate URLs

- [`requestAccess(completionHandler:)`](avexternalstoragedevice/requestaccess(completionhandler_)~de8f25.md) — Requests access to an external storage device on behalf of your app, which can present a dialog to a person on their device’s display.

### Generating URLs for image assets

- [`nextAvailableURLs(withPathExtensions:)`](avexternalstoragedevice/nextavailableurls(withpathextensions_)~ce2b54.md) — Generates an array of security scoped URLs that are compliant for digital camera formats, where each element has a different path extension.

### Inspecting a storage device

- [`isConnected`](avexternalstoragedevice/isconnected.md) — A Boolean value that indicates whether the system has a connection to the external storage device.
- [`displayName`](avexternalstoragedevice/displayname.md) — The name of an external storage device that’s appropriate for a user interface.
- [`uuid`](avexternalstoragedevice/uuid.md) — The external storage device’s unique identifier.
- [`freeSize`](avexternalstoragedevice/freesize.md) — The amount of free storage space, in bytes, that’s available on the external storage device.
- [`totalSize`](avexternalstoragedevice/totalsize.md) — The total amount of storage space, in bytes, that’s available on the external storage device.
- [`isNotRecommendedForCaptureUse`](avexternalstoragedevice/isnotrecommendedforcaptureuse.md) — A Boolean value that indicates whether the external storage device is suitable for camera capture. *(deprecated)*
- [`reasonsNotRecommendedForCaptureUse`](avexternalstoragedevice/reasonsnotrecommendedforcaptureuse.md)
- [`AVExternalStorageDevice.ReasonNotRecommendedForCaptureUse`](avexternalstoragedevice/reasonnotrecommendedforcaptureuse.md)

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
- [`AVExternalStorageDeviceDiscoverySession`](avexternalstoragedevicediscoverysession.md) — Informs your app when the external storage devices connect to and disconnect from the system.
