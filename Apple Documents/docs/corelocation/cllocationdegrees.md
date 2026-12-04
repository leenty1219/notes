---
title: "CLLocationDegrees"
path: /documentation/corelocation/cllocationdegrees
url: https://developer.apple.com/documentation/corelocation/cllocationdegrees
kind: typealias
module: Core Location
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CLLocationDegrees

*Type Alias*

A latitude or longitude value specified in degrees.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
typealias CLLocationDegrees = Double
```

## See Also

### Running the heading service

- [`startUpdatingHeading()`](cllocationmanager/startupdatingheading().md) — Starts the generation of updates that report the user’s current heading.
- [`stopUpdatingHeading()`](cllocationmanager/stopupdatingheading().md) — Stops the generation of heading updates.
- [`dismissHeadingCalibrationDisplay()`](cllocationmanager/dismissheadingcalibrationdisplay().md) — Dismisses the heading calibration view from the screen immediately.
- [`headingFilter`](cllocationmanager/headingfilter.md) — The minimum angular change in degrees required to generate new heading events.
- [`kCLHeadingFilterNone`](kclheadingfilternone.md) — A constant indicating that all header values should be reported.
- [`headingBody`](cllocationmanager/headingbody.md) — A physical body or view that defines the reference orientation for heading calculations.
- [`headingOrientation`](cllocationmanager/headingorientation.md) — The device orientation to use when computing heading values. *(deprecated)*
- [`CLDeviceOrientation`](cldeviceorientation.md) — Constants indicating the physical orientation of the device.
