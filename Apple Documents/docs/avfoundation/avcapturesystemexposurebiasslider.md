---
title: "AVCaptureSystemExposureBiasSlider"
path: /documentation/avfoundation/avcapturesystemexposurebiasslider
url: https://developer.apple.com/documentation/avfoundation/avcapturesystemexposurebiasslider
kind: class
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+"
---

# AVCaptureSystemExposureBiasSlider

*Class*

A control that adjusts the exposure bias of a capture device within the system-recommended range.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+

```swift
class AVCaptureSystemExposureBiasSlider
```

## Mentioned in

- [Enhancing your app experience with the Camera Control](enhancing-your-app-experience-with-the-camera-control.md)

## Overview

This control defines its range by querying the [`systemRecommendedExposureBiasRange`](avcapturedevice/format/systemrecommendedexposurebiasrange.md) property of the device’s active format. If a device’s [`activeFormat`](avcapturedevice/activeformat.md) value changes, the slider updates its range with the new format’s system-recommended value.

To use this control, add it to the capture session by calling the session’s [`addControl(_:)`](avcapturesession/addcontrol(__)~4ea482.md) method.

## Topics

### Creating an exposure bias slider

- [`init(device:)`](avcapturesystemexposurebiasslider/init(device_)~3cfc92.md) — Creates a slider to control the exposure bias of the specified capture device.
- [`init(device:action:)`](avcapturesystemexposurebiasslider/init(device_action_)~426f30.md) — Creates a slider to control the exposure bias of the specified capture device with an action to respond to exposure bias changes.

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
- [`AVCaptureSystemZoomSlider`](avcapturesystemzoomslider.md) — A control that adjusts the video zoom factor of a capture device within the system-recommended range.
- [`AVCaptureSlider`](avcaptureslider.md) — A slider control that selects a value from a bounded range.
- [`AVCaptureIndexPicker`](avcaptureindexpicker.md) — A control for selecting from a set of mutually exclusive values by index.
