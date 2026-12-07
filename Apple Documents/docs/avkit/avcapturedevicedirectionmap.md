---
title: "AVCaptureDeviceDirectionMap"
path: /documentation/avkit/avcapturedevicedirectionmap
url: https://developer.apple.com/documentation/avkit/avcapturedevicedirectionmap
kind: class
module: AVKit
platforms: "iOS 27.1+, iPadOS 27.1+, Mac Catalyst 27.1+"
---

# AVCaptureDeviceDirectionMap

*Class*

An object that groups the cameras a coordinator tracks by the direction they face.

**Availability:** iOS 27.1+, iPadOS 27.1+, Mac Catalyst 27.1+

```swift
class AVCaptureDeviceDirectionMap
```

## Mentioned in

- [Choosing a camera by the direction it faces](choosing-a-camera-by-the-direction-it-faces.md)

## Overview

You don’t create instances of `AVCaptureDeviceDirectionMap` directly. An [`AVCaptureDeviceDirectionCoordinator`](avcapturedevicedirectioncoordinator.md) object creates a map for the view you give it, and passes an updated map to your change handler each time a camera changes direction.

A map groups the device types you gave the coordinator into two arrays, using the view as the point of reference. The [`forwardFacingDeviceDescriptors`](avcapturedevicedirectionmap/forwardfacingdevicedescriptors.md) array describes the cameras that face the same direction as the view, toward the person looking at it. The [`backwardFacingDeviceDescriptors`](avcapturedevicedirectionmap/backwardfacingdevicedescriptors.md) array describes the cameras that face the other way, toward the scene beyond it. Each array holds [`AVCaptureDeviceDescriptor`](avcapturedevicedescriptor.md) values rather than capture devices.

> **Note**
>
> Either array can be empty when no camera is available or applicable for the current configuration.

## Topics

### Reading the camera directions

- [`forwardFacingDeviceDescriptors`](avcapturedevicedirectionmap/forwardfacingdevicedescriptors.md) — Descriptions of the capture devices that face the same direction as the view.
- [`backwardFacingDeviceDescriptors`](avcapturedevicedirectionmap/backwardfacingdevicedescriptors.md) — Descriptions of the capture devices that face away from the view.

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
- [`AVCaptureDeviceDescriptor`](avcapturedevicedescriptor.md) — An object that identifies a capture device and is safe to pass between actors.
