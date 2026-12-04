---
title: "headingFilter"
path: /documentation/corelocation/cllocationmanager/headingfilter
url: https://developer.apple.com/documentation/corelocation/cllocationmanager/headingfilter
kind: property
module: Core Location
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.15+, watchOS 2.0+"
---

# headingFilter

*Instance Property*

The minimum angular change in degrees required to generate new heading events.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.15+, watchOS 2.0+

```swift
var headingFilter: CLLocationDegrees { get set }
```

## Discussion

The angular distance is measured relative to the last delivered heading event. Use the value [`kCLHeadingFilterNone`](../kclheadingfilternone.md) to be notified of all movements. The default value of this property is `1` degree.

## See Also

### Running the heading service

- [`startUpdatingHeading()`](startupdatingheading().md) — Starts the generation of updates that report the user’s current heading.
- [`stopUpdatingHeading()`](stopupdatingheading().md) — Stops the generation of heading updates.
- [`dismissHeadingCalibrationDisplay()`](dismissheadingcalibrationdisplay().md) — Dismisses the heading calibration view from the screen immediately.
- [`kCLHeadingFilterNone`](../kclheadingfilternone.md) — A constant indicating that all header values should be reported.
- [`CLLocationDegrees`](../cllocationdegrees.md) — A latitude or longitude value specified in degrees.
- [`headingBody`](headingbody.md) — A physical body or view that defines the reference orientation for heading calculations.
- [`headingOrientation`](headingorientation.md) — The device orientation to use when computing heading values. *(deprecated)*
- [`CLDeviceOrientation`](../cldeviceorientation.md) — Constants indicating the physical orientation of the device.
