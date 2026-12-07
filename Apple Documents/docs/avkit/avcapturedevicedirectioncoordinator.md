---
title: "AVCaptureDeviceDirectionCoordinator"
path: /documentation/avkit/avcapturedevicedirectioncoordinator
url: https://developer.apple.com/documentation/avkit/avcapturedevicedirectioncoordinator
kind: class
module: AVKit
platforms: "iOS 27.1+, iPadOS 27.1+, Mac Catalyst 27.1+"
---

# AVCaptureDeviceDirectionCoordinator

*Class*

An object that tracks the direction each camera faces in relation to a view.

**Availability:** iOS 27.1+, iPadOS 27.1+, Mac Catalyst 27.1+

```swift
class AVCaptureDeviceDirectionCoordinator
```

## Mentioned in

- [Choosing a camera by the direction it faces](choosing-a-camera-by-the-direction-it-faces.md)

## Overview

A coordinator reports the direction each camera faces in relation to one view of your interface. It groups the cameras into the ones that face toward the person looking at that view, and the ones that face away. On a device with more than one display, a camera can change direction as the person opens, closes, or turns the device. The same camera captures that person in one configuration and the scene beyond the view in another. The [`position`](../avfoundation/avcapturedevice/position-swift.property.md) property is a fixed characteristic of the camera hardware, and it doesn’t change as the device does. Don’t read the direction a camera faces from it, because two cameras that report different positions can face the same way. Only a coordinator reports direction, and reports it again each time it changes.

Create a coordinator on the main actor, and pass the view that shows your preview and the device types your app captures from. The view is the coordinator’s frame of reference rather than something it draws into. Hold a strong reference to the coordinator for as long as that view stays onscreen.

Include your rear cameras alongside your front ones, because a rear camera can end up facing the person when they open or close the device, or when your view moves to a display that faces in the opposite direction.

> **Important**
>
> If your app shows a preview on more than one display at once, create a coordinator for each view. Each reports direction in relation to its own view, so the same camera can be forward facing to one and backward facing to the other.

Read [`deviceDirections`](avcapturedevicedirectioncoordinator/devicedirections.md) for the direction of each camera at that moment, and pass a change handler to learn about later changes. The coordinator calls the handler on the main actor soon after you create it, then again on every change. In the following example, an observer creates a coordinator and hands each new forward-facing camera to the object that owns the capture session:

```swift
import AVKit

@MainActor
final class DirectionObserver {

    private var coordinator: AVCaptureDeviceDirectionCoordinator?

    func startObserving(previewView: UIView) {
        coordinator = AVCaptureDeviceDirectionCoordinator(
            view: previewView,
            deviceTypes: [.builtInOuterUltraWideCamera, .builtInInnerUltraWideCamera]
        ) { [weak self] deviceDirections in
            // Capture from the first camera that faces the person using the app.
            guard let descriptor = deviceDirections.forwardFacingDeviceDescriptors.first else { return }
            self?.selectCamera(with: descriptor)
        }
    }
}
```

The map names each camera with an [`AVCaptureDeviceDescriptor`](avcapturedevicedescriptor.md), which identifies a camera without being one. Pass the descriptor to the actor that owns your capture session, and create the [`AVCaptureDevice`](../avfoundation/avcapturedevice.md) there, because configuring a capture device doesn’t belong on the main actor.

## Topics

### Creating a coordinator

- [`init(view:deviceTypes:changeHandler:)`](avcapturedevicedirectioncoordinator/init(view_devicetypes_changehandler_)~aab6a5.md) — Creates a coordinator that reports the direction cameras face in relation to the specified view.

### Reading the camera directions

- [`deviceDirections`](avcapturedevicedirectioncoordinator/devicedirections.md) — The current direction of each camera the coordinator monitors, in relation to its view.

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

### Camera facing direction

- [Choosing a camera by the direction it faces](choosing-a-camera-by-the-direction-it-faces.md) — Find out which way each camera faces, and follow the change as someone opens and closes the device.
- [`AVCaptureDeviceDirectionMap`](avcapturedevicedirectionmap.md) — An object that groups the cameras a coordinator tracks by the direction they face.
- [`AVCaptureDeviceDescriptor`](avcapturedevicedescriptor.md) — An object that identifies a capture device and is safe to pass between actors.
