---
title: "AVCaptureSystemZoomSlider"
path: /documentation/avfoundation/avcapturesystemzoomslider
url: https://developer.apple.com/documentation/avfoundation/avcapturesystemzoomslider
kind: class
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+"
---

# AVCaptureSystemZoomSlider

*Class*

A control that adjusts the video zoom factor of a capture device within the system-recommended range.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+

```swift
class AVCaptureSystemZoomSlider
```

## Mentioned in

- [Enhancing your app experience with the Camera Control](enhancing-your-app-experience-with-the-camera-control.md)

## Overview

The system sets the slider’s range to the value of the [`systemRecommendedVideoZoomRange`](avcapturedevice/format/systemrecommendedvideozoomrange.md) property of the device’s active format. If a device’s [`activeFormat`](avcapturedevice/activeformat.md) value changes, the slider updates its range to the new format’s recommendation.

To use this control, add it to the capture session by calling the session’s [`addControl(_:)`](avcapturesession/addcontrol(__)~4ea482.md) method.

## Topics

### Creating a zoom slider

- [`init(device:)`](avcapturesystemzoomslider/init(device_)~3cfc92.md) — Creates a slider to control the video zoom factor of a capture device.
- [`init(device:action:)`](avcapturesystemzoomslider/init(device_action_)~426f30.md) — Creates a slider to control the zoom level of the specified capture device with an action to respond to zoom changes.

## Relationships

### Inherits From

- [`AVCaptureControl`](avcapturecontrol.md) — An abstract base class for controls that interact with the camera system.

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
- [`AVCaptureControl`](avcapturecontrol.md) — An abstract base class for controls that interact with the camera system.
- [`AVCaptureSystemExposureBiasSlider`](avcapturesystemexposurebiasslider.md) — A control that adjusts the exposure bias of a capture device within the system-recommended range.
- [`AVCaptureSlider`](avcaptureslider.md) — A slider control that selects a value from a bounded range.
- [`AVCaptureIndexPicker`](avcaptureindexpicker.md) — A control for selecting from a set of mutually exclusive values by index.
