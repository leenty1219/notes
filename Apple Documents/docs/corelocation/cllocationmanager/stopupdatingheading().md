---
title: "stopUpdatingHeading()"
path: /documentation/corelocation/cllocationmanager/stopupdatingheading()
url: https://developer.apple.com/documentation/corelocation/cllocationmanager/stopupdatingheading()
kind: method
module: Core Location
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, watchOS 2.0+"
---

# stopUpdatingHeading()

*Instance Method*

Stops the generation of heading updates.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, watchOS 2.0+

```swift
func stopUpdatingHeading()
```

## Discussion

Call this method whenever your code no longer needs to receive heading-related events. Disabling event delivery gives the receiver the option of disabling the appropriate hardware (and thereby saving power) when no clients need location data. You can always restart the generation of heading updates by calling the [`startUpdatingHeading()`](startupdatingheading().md) method again.

If a compatible iPad or iPhone app calls this method when running in visionOS, the method does nothing.

## See Also

### Running the heading service

- [`startUpdatingHeading()`](startupdatingheading().md) — Starts the generation of updates that report the user’s current heading.
- [`dismissHeadingCalibrationDisplay()`](dismissheadingcalibrationdisplay().md) — Dismisses the heading calibration view from the screen immediately.
- [`headingFilter`](headingfilter.md) — The minimum angular change in degrees required to generate new heading events.
- [`kCLHeadingFilterNone`](../kclheadingfilternone.md) — A constant indicating that all header values should be reported.
- [`CLLocationDegrees`](../cllocationdegrees.md) — A latitude or longitude value specified in degrees.
- [`headingBody`](headingbody.md) — A physical body or view that defines the reference orientation for heading calculations.
- [`headingOrientation`](headingorientation.md) — The device orientation to use when computing heading values. *(deprecated)*
- [`CLDeviceOrientation`](../cldeviceorientation.md) — Constants indicating the physical orientation of the device.
