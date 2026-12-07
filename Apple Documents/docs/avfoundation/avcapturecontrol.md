---
title: "AVCaptureControl"
path: /documentation/avfoundation/avcapturecontrol
url: https://developer.apple.com/documentation/avfoundation/avcapturecontrol
kind: class
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+"
---

# AVCaptureControl

*Class*

An abstract base class for controls that interact with the camera system.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+

```swift
class AVCaptureControl
```

## Mentioned in

- [Enhancing your app experience with the Camera Control](enhancing-your-app-experience-with-the-camera-control.md)

## Overview

Capture controls provide the interface for interacting with the camera system from the Camera Control button on iPhone 16 devices. The framework provides several concrete subclasses of this class that allow apps to access built-in functionality and define custom controls.

## Topics

### Setting the enabled state

- [`isEnabled`](avcapturecontrol/isenabled.md) — A Boolean value that indicates whether this control supports user interaction.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`AVCaptureIndexPicker`](avcaptureindexpicker.md) — A control for selecting from a set of mutually exclusive values by index.
- [`AVCaptureSlider`](avcaptureslider.md) — A slider control that selects a value from a bounded range.
- [`AVCaptureSystemExposureBiasSlider`](avcapturesystemexposurebiasslider.md) — A control that adjusts the exposure bias of a capture device within the system-recommended range.
- [`AVCaptureSystemZoomSlider`](avcapturesystemzoomslider.md) — A control that adjusts the video zoom factor of a capture device within the system-recommended range.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Capture controls

- [Enhancing your app experience with the Camera Control](enhancing-your-app-experience-with-the-camera-control.md) — Provide direct access to your camera app’s features to help people quickly capture the perfect shot.
- [`AVCaptureSystemZoomSlider`](avcapturesystemzoomslider.md) — A control that adjusts the video zoom factor of a capture device within the system-recommended range.
- [`AVCaptureSystemExposureBiasSlider`](avcapturesystemexposurebiasslider.md) — A control that adjusts the exposure bias of a capture device within the system-recommended range.
- [`AVCaptureSlider`](avcaptureslider.md) — A slider control that selects a value from a bounded range.
- [`AVCaptureIndexPicker`](avcaptureindexpicker.md) — A control for selecting from a set of mutually exclusive values by index.
