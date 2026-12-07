---
title: "AVCaptureDevice.RotationCoordinator"
path: /documentation/avfoundation/avcapturedevice/rotationcoordinator
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/rotationcoordinator
kind: class
module: AVFoundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+"
---

# AVCaptureDevice.RotationCoordinator

*Class*

A class that monitors the physical orientation of a capture device and provides adjustment angles to keep images level, relative to gravity.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+

```swift
class RotationCoordinator
```

## Overview

Correctly rotate the photos and movies your app captures, and optionally, a live camera preview, by applying a coordinator’s [`videoRotationAngleForHorizonLevelCapture`](rotationcoordinator/videorotationangleforhorizonlevelcapture.md) and [`videoRotationAngleForHorizonLevelPreview`](rotationcoordinator/videorotationangleforhorizonlevelpreview.md) properties, respectively. Each rotation coordinator instance updates its properties so that your app can observe them and immediately apply them to the relevant components.

## Topics

### Creating a rotation coordinator

- [`init(device:previewLayer:)`](rotationcoordinator/init(device_previewlayer_)~3fc204.md) — Creates a coordinator that provides separate compensation angles for content your app takes with a capture device, and for your app’s camera preview.

### Compensating for a device’s rotation

- [`videoRotationAngleForHorizonLevelCapture`](rotationcoordinator/videorotationangleforhorizonlevelcapture.md) — An angle the coordinator provides your app to apply to photos or videos it captures with the device so that they’re level relative to gravity.
- [`videoRotationAngleForHorizonLevelPreview`](rotationcoordinator/videorotationangleforhorizonlevelpreview.md) — An angle the coordinator provides your app to apply to the preview layer so that it’s level relative to gravity.
- [`videoRotationAngleRelative(toDeviceOrientation:)`](rotationcoordinator/videorotationanglerelative(todeviceorientation_)~990f7e.md) — An angle the coordinator provides your app to apply to photos or videos it takes with the capture device so that they’re upright relative to an orientation your app provides.

### Inspecting a coordinator’s configuration

- [`device`](rotationcoordinator/device.md) — The capture device the coordinator monitors to track its physical rotation.
- [`previewLayer`](rotationcoordinator/previewlayer.md) — The layer that displays a camera preview the coordinator calculates a video rotation angle for.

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
