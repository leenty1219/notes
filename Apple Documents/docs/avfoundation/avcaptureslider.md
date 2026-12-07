---
title: "AVCaptureSlider"
path: /documentation/avfoundation/avcaptureslider
url: https://developer.apple.com/documentation/avfoundation/avcaptureslider
kind: class
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+"
---

# AVCaptureSlider

*Class*

A slider control that selects a value from a bounded range.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+

```swift
class AVCaptureSlider
```

## Mentioned in

- [Enhancing your app experience with the Camera Control](enhancing-your-app-experience-with-the-camera-control.md)

## Overview

Sliders are appropriate for controls that provide a single float value.

## Topics

### Creating a slider

- [`init(_:symbolName:in:)`](avcaptureslider/init(__symbolname_in_)~804d66.md) — Creates a continuous slider control that selects a value from a bounded range.
- [`init(_:symbolName:in:step:)`](avcaptureslider/init(__symbolname_in_step_)~591f8b.md) — Creates a discrete slider control that selects a stepped value from a bounded range.
- [`init(_:symbolName:values:)`](avcaptureslider/init(__symbolname_values_)~6ebca6.md) — Creates a discrete slider control that selects a value from a list.

### Handling interaction

- [`setActionQueue(_:action:)`](avcaptureslider/setactionqueue(__action_)~5157c8.md) — Sets the action to perform on the specified dispatch queue when the control’s value changes.

### Accessing the control value

- [`value`](avcaptureslider/value.md) — The current value of the slider.
- [`prominentValues`](avcaptureslider/prominentvalues-199dz.md) — Values in this array may receive unique visual representations or behaviors.
- [`localizedValueFormat`](avcaptureslider/localizedvalueformat.md) — A localized string that defines the presentation of the slider’s value.

### Setting an accessibility identifier

- [`accessibilityIdentifier`](avcaptureslider/accessibilityidentifier.md) — A string identifier for the slider.

### Inspecting presentation attributes

- [`symbolName`](avcaptureslider/symbolname.md) — The name of the SF Symbol that represents this control.
- [`localizedTitle`](avcaptureslider/localizedtitle.md) — A localized title that describes the control’s action.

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
- [`AVCaptureSystemExposureBiasSlider`](avcapturesystemexposurebiasslider.md) — A control that adjusts the exposure bias of a capture device within the system-recommended range.
- [`AVCaptureIndexPicker`](avcaptureindexpicker.md) — A control for selecting from a set of mutually exclusive values by index.
