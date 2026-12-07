---
title: "AVCaptureDeviceDescriptor"
path: /documentation/avkit/avcapturedevicedescriptor
url: https://developer.apple.com/documentation/avkit/avcapturedevicedescriptor
kind: class
module: AVKit
platforms: "iOS 27.1+, iPadOS 27.1+, Mac Catalyst 27.1+"
---

# AVCaptureDeviceDescriptor

*Class*

An object that identifies a capture device and is safe to pass between actors.

**Availability:** iOS 27.1+, iPadOS 27.1+, Mac Catalyst 27.1+

```swift
class AVCaptureDeviceDescriptor
```

## Mentioned in

- [Choosing a camera by the direction it faces](choosing-a-camera-by-the-direction-it-faces.md)

## Overview

A descriptor is a [`Sendable`](../swift/sendable.md) representation of a capture device. An [`AVCaptureDeviceDirectionCoordinator`](avcapturedevicedirectioncoordinator.md) object reports descriptors on the main actor, where the capture APIs in AVFoundation shouldn’t run. Pass a descriptor to a background actor and create the [`AVCaptureDevice`](../avfoundation/avcapturedevice.md) there. Read its properties on the main actor to update your interface.

You don’t create `AVCaptureDeviceDescriptor` objects directly. An [`AVCaptureDeviceDirectionMap`](avcapturedevicedirectionmap.md) object reports the cameras facing each direction as arrays of descriptors.

## Topics

### Identifying the device

- [`uniqueID`](avcapturedevicedescriptor/uniqueid.md) — An identifier that uniquely identifies the device’s camera.
- [`localizedName`](avcapturedevicedescriptor/localizedname.md) — A name for the camera that’s suitable for display in your interface.

### Inspecting the device’s characteristics

- [`deviceType`](avcapturedevicedescriptor/devicetype.md) — The kind of camera, such as a wide-angle or telephoto camera.
- [`mediaTypes`](avcapturedevicedescriptor/mediatypes.md) — The kinds of media the camera captures.
- [`position`](avcapturedevicedescriptor/position.md) — The physical position of the camera on the device.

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
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Camera facing direction

- [Choosing a camera by the direction it faces](choosing-a-camera-by-the-direction-it-faces.md) — Find out which way each camera faces, and follow the change as someone opens and closes the device.
- [`AVCaptureDeviceDirectionCoordinator`](avcapturedevicedirectioncoordinator.md) — An object that tracks the direction each camera faces in relation to a view.
- [`AVCaptureDeviceDirectionMap`](avcapturedevicedirectionmap.md) — An object that groups the cameras a coordinator tracks by the direction they face.
