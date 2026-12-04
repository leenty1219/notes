---
title: "AVRouteDetector"
path: /documentation/avfoundation/avroutedetector
url: https://developer.apple.com/documentation/avfoundation/avroutedetector
kind: class
module: AVFoundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+"
---

# AVRouteDetector

*Class*

An object that detects available media playback routes.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+

```swift
class AVRouteDetector
```

## Mentioned in

- [Supporting AirPlay in your app](supporting-airplay-in-your-app.md)

## Overview

If you enable route detection, the object reports whether it detects multiple playback routes. If it does, use [`AVRoutePickerView`](../avkit/avroutepickerview.md) to present the UI for the user to select an appropriate route.

## Topics

### Detecting routes

- [`isRouteDetectionEnabled`](avroutedetector/isroutedetectionenabled.md) — A Boolean value that indicates whether route detection is in an enabled state.
- [`multipleRoutesDetected`](avroutedetector/multipleroutesdetected.md) — A Boolean value that indicates whether the object detects more than one playback route.
- [`AVRouteDetectorMultipleRoutesDetectedDidChange`](../foundation/nsnotification/name-swift.struct/avroutedetectormultipleroutesdetecteddidchange.md) — A notification the system posts when changes occur to its detected routes.

### Deprecated

- [`detectsCustomRoutes`](avroutedetector/detectscustomroutes.md) — A Boolean value that indicates whether route detection includes custom routes. *(deprecated)*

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
