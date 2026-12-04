---
title: "AVCaptureSmartFramingMonitor"
path: /documentation/avfoundation/avcapturesmartframingmonitor
url: https://developer.apple.com/documentation/avfoundation/avcapturesmartframingmonitor
kind: class
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+"
---

# AVCaptureSmartFramingMonitor

*Class*

An object associated with a capture device that monitors the scene and suggests an optimal framing.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+

```swift
class AVCaptureSmartFramingMonitor
```

## Mentioned in

- [Adopting smart framing in your camera app](adopting-smart-framing-in-your-camera-app.md)

## Overview

A smart framing monitor observes its associated device for objects of interest entering and exiting the camera’s field of view and recommends an optimal framing for good photographic composition. This framing recommendation consists of an aspect ratio and zoom factor. You may respond to the device’s framing recommendation by calling [`setDynamicAspectRatio(_:completionHandler:)`](avcapturedevice/setdynamicaspectratio(__completionhandler_)~bfef3d.md) and setting [`videoZoomFactor`](avcapturedevice/videozoomfactor.md) on the associated device in whatever order best matches your animation between old and new framings.

## Topics

### Configuring framings

- [`supportedFramings`](avcapturesmartframingmonitor/supportedframings.md) — An array of framings supported by the monitor in its current configuration.
- [`enabledFramings`](avcapturesmartframingmonitor/enabledframings.md) — An array of framings that the monitor is allowed to suggest.
- [`recommendedFraming`](avcapturesmartframingmonitor/recommendedframing.md) — The latest recommended framing from the monitor.

### Managing the life cycle

- [`isMonitoring`](avcapturesmartframingmonitor/ismonitoring.md) — Yes when the receiver is actively monitoring.
- [`startMonitoring()`](avcapturesmartframingmonitor/startmonitoring().md) — Begins monitoring the device’s active scene and making framing recommendations.
- [`stopMonitoring()`](avcapturesmartframingmonitor/stopmonitoring().md) — Stops monitoring the device’s active scene and making framing recommendations.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Observable`](../observation/observable.md) — A type that emits notifications to observers when underlying data changes.

## See Also

### Configuring smart framing

- [`smartFramingMonitor`](avcapturedevice/smartframingmonitor.md) — A monitor owned by the device that recommends an optimal framing based on the content in the scene.
- [`AVCaptureFraming`](avcaptureframing.md) — A framing, consisting of an aspect ratio and a zoom factor.
