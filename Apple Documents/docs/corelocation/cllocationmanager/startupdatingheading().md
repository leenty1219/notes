---
title: "startUpdatingHeading()"
path: /documentation/corelocation/cllocationmanager/startupdatingheading()
url: https://developer.apple.com/documentation/corelocation/cllocationmanager/startupdatingheading()
kind: method
module: Core Location
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.15+, watchOS 2.0+"
---

# startUpdatingHeading()

*Instance Method*

Starts the generation of updates that report the user’s current heading.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.15+, watchOS 2.0+

```swift
func startUpdatingHeading()
```

## Mentioned in

- [Getting heading and course information](../getting-heading-and-course-information.md)

## Discussion

This method returns immediately. Calling this method when the receiver is stopped causes it to obtain an initial heading and notify your delegate. After that, the receiver generates update events when the value in the [`headingFilter`](headingfilter.md) property is exceeded.

Before calling this method, you should always check the [`headingAvailable`](headingavailable-swift.property.md) property to see whether heading information is supported on the current device. If heading information is not supported, calling this method has no effect and does not result in the delivery of events to your delegate.

Calling this method several times in succession does not automatically result in new events being generated. Calling [`stopUpdatingHeading()`](stopupdatingheading().md) in between, however, does cause a new initial event to be sent the next time you call this method.

If you start this service and your app is suspended, the system stops the delivery of events until your app starts running again (either in the foreground or background). If your app is terminated, the delivery of new heading events stops altogether and must be restarted by your code when the app is relaunched.

Heading events are delivered to the [`locationManager(_:didUpdateHeading:)`](../cllocationmanagerdelegate/locationmanager(__didupdateheading_)~81112b.md) method of your delegate. If there is an error, the location manager calls the [`locationManager(_:didFailWithError:)`](../cllocationmanagerdelegate/locationmanager(__didfailwitherror_)~74d263.md) method of your delegate instead.

If a compatible iPad or iPhone app calls this method when running in visionOS, the method does nothing.

## Topics

### Related documentation

- [`headingAvailable`](headingavailable-swift.property.md) — A Boolean value indicating whether the location manager is able to generate heading-related events. *(deprecated)*

## See Also

### Running the heading service

- [`stopUpdatingHeading()`](stopupdatingheading().md) — Stops the generation of heading updates.
- [`dismissHeadingCalibrationDisplay()`](dismissheadingcalibrationdisplay().md) — Dismisses the heading calibration view from the screen immediately.
- [`headingFilter`](headingfilter.md) — The minimum angular change in degrees required to generate new heading events.
- [`kCLHeadingFilterNone`](../kclheadingfilternone.md) — A constant indicating that all header values should be reported.
- [`CLLocationDegrees`](../cllocationdegrees.md) — A latitude or longitude value specified in degrees.
- [`headingBody`](headingbody.md) — A physical body or view that defines the reference orientation for heading calculations.
- [`headingOrientation`](headingorientation.md) — The device orientation to use when computing heading values. *(deprecated)*
- [`CLDeviceOrientation`](../cldeviceorientation.md) — Constants indicating the physical orientation of the device.
