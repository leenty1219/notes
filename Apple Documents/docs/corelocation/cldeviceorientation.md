---
title: "CLDeviceOrientation"
path: /documentation/corelocation/cldeviceorientation
url: https://developer.apple.com/documentation/corelocation/cldeviceorientation
kind: enum
module: Core Location
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CLDeviceOrientation

*Enumeration*

Constants indicating the physical orientation of the device.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
enum CLDeviceOrientation
```

## Topics

### Device Orientations

- [`CLDeviceOrientation.unknown`](cldeviceorientation/unknown.md) — The orientation is currently not known.
- [`CLDeviceOrientation.portrait`](cldeviceorientation/portrait.md) — The device is in portrait mode, with the device held upright and the home button at the bottom.
- [`CLDeviceOrientation.portraitUpsideDown`](cldeviceorientation/portraitupsidedown.md) — The device is in portrait mode but upside down, with the device held upright and the home button at the top.
- [`CLDeviceOrientation.landscapeLeft`](cldeviceorientation/landscapeleft.md) — The device is in landscape mode, with the device held upright and the home button on the right side.
- [`CLDeviceOrientation.landscapeRight`](cldeviceorientation/landscaperight.md) — The device is in landscape mode, with the device held upright and the home button on the left side.
- [`CLDeviceOrientation.faceUp`](cldeviceorientation/faceup.md) — The device is held parallel to the ground with the screen facing upwards.
- [`CLDeviceOrientation.faceDown`](cldeviceorientation/facedown.md) — The device is held parallel to the ground with the screen facing downwards.

### Initializers

- [`init(rawValue:)`](cldeviceorientation/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Running the heading service

- [`startUpdatingHeading()`](cllocationmanager/startupdatingheading().md) — Starts the generation of updates that report the user’s current heading.
- [`stopUpdatingHeading()`](cllocationmanager/stopupdatingheading().md) — Stops the generation of heading updates.
- [`dismissHeadingCalibrationDisplay()`](cllocationmanager/dismissheadingcalibrationdisplay().md) — Dismisses the heading calibration view from the screen immediately.
- [`headingFilter`](cllocationmanager/headingfilter.md) — The minimum angular change in degrees required to generate new heading events.
- [`kCLHeadingFilterNone`](kclheadingfilternone.md) — A constant indicating that all header values should be reported.
- [`CLLocationDegrees`](cllocationdegrees.md) — A latitude or longitude value specified in degrees.
- [`headingBody`](cllocationmanager/headingbody.md) — A physical body or view that defines the reference orientation for heading calculations.
- [`headingOrientation`](cllocationmanager/headingorientation.md) — The device orientation to use when computing heading values. *(deprecated)*
