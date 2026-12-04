---
title: "AVCaptureIndexPicker"
path: /documentation/avfoundation/avcaptureindexpicker
url: https://developer.apple.com/documentation/avfoundation/avcaptureindexpicker
kind: class
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+"
---

# AVCaptureIndexPicker

*Class*

A control for selecting from a set of mutually exclusive values by index.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+

```swift
class AVCaptureIndexPicker
```

## Mentioned in

- [Enhancing your app experience with the Camera Control](enhancing-your-app-experience-with-the-camera-control.md)

## Overview

Index pickers are appropriate for controls that provide an indexed container of values.

## Topics

### Creating an index picker

- [`init(_:symbolName:numberOfIndexes:)`](avcaptureindexpicker/init(__symbolname_numberofindexes_)~c2bf1b.md) — Creates a control to pick a value from the specified number of indexes.
- [`init(_:symbolName:numberOfIndexes:localizedTitleTransform:)`](avcaptureindexpicker/init(__symbolname_numberofindexes_localizedtitletransform_)~704eb2.md) — Creates a control to pick a value from the specified number of indices.
- [`init(_:symbolName:localizedIndexTitles:)`](avcaptureindexpicker/init(__symbolname_localizedindextitles_)~7cbfb4.md) — Creates an object to select an index from a set of values.

### Handling interaction

- [`setActionQueue(_:action:)`](avcaptureindexpicker/setactionqueue(__action_)~5157c8.md) — Sets the action to perform on the specified dispatch queue when the control’s value changes.

### Accessing the control value

- [`selectedIndex`](avcaptureindexpicker/selectedindex.md) — The currently selected index.
- [`numberOfIndexes`](avcaptureindexpicker/numberofindexes.md) — The number of index values the control provides.

### Setting an accessibility identifier

- [`accessibilityIdentifier`](avcaptureindexpicker/accessibilityidentifier.md) — A string identifier for this control.

### Inspecting presentation attributes

- [`symbolName`](avcaptureindexpicker/symbolname.md) — The name of the SF Symbol that represents this control.
- [`localizedTitle`](avcaptureindexpicker/localizedtitle.md) — A localized title that describes the control’s action.
- [`localizedIndexTitles`](avcaptureindexpicker/localizedindextitles.md) — The titles to present for each index.

### Initializers

- [`init(localizedTitle:symbolName:localizedIndexTitles:)`](avcaptureindexpicker/init(localizedtitle_symbolname_localizedindextitles_)~9410a9.md)
- [`init(localizedTitle:symbolName:numberOfIndexes:)`](avcaptureindexpicker/init(localizedtitle_symbolname_numberofindexes_)~32b84a.md)
- [`init(localizedTitle:symbolName:numberOfIndexes:localizedTitleTransform:)`](avcaptureindexpicker/init(localizedtitle_symbolname_numberofindexes_localizedtitletransform_)~66a6b9.md)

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
- [`AVCaptureSlider`](avcaptureslider.md) — A slider control that selects a value from a bounded range.
