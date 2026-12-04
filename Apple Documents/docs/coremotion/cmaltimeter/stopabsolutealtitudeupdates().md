---
title: "stopAbsoluteAltitudeUpdates()"
path: /documentation/coremotion/cmaltimeter/stopabsolutealtitudeupdates()
url: https://developer.apple.com/documentation/coremotion/cmaltimeter/stopabsolutealtitudeupdates()
kind: method
module: Core Motion
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, watchOS 8.0+"
---

# stopAbsoluteAltitudeUpdates()

*Instance Method*

Stops the delivery of absolute altitude data for this altimeter object.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, watchOS 8.0+

```swift
func stopAbsoluteAltitudeUpdates()
```

## Discussion

Calling this method ends the delivery of absolute altitude events and releases the references to the operation queue and block that you specified in the [`startAbsoluteAltitudeUpdates(to:withHandler:)`](startabsolutealtitudeupdates(to_withhandler_)~3d192e.md) method. If you haven’t started delivering data, or if you’ve already called `stopAbsoluteAltitudeUpdates()`, this method does nothing.

> **Note**
>
>  Absolute altitude is only available on iPhone 12 and later and Apple Watch 6 or SE and later.

## See Also

### Starting and Stopping Altitude Updates

- [`startAbsoluteAltitudeUpdates(to:withHandler:)`](startabsolutealtitudeupdates(to_withhandler_)~3d192e.md) — Starts the delivery of absolute altitude data to the specified handler.
- [`CMAbsoluteAltitudeHandler`](../cmabsolutealtitudehandler.md) — A block for receiving absolute altitude data.
- [`startRelativeAltitudeUpdates(to:withHandler:)`](startrelativealtitudeupdates(to_withhandler_)~3b24c3.md) — Starts the delivery of relative altitude data to the specified handler.
- [`stopRelativeAltitudeUpdates()`](stoprelativealtitudeupdates().md) — Stops the delivery of relative altitude data for the altimeter object.
- [`CMAltitudeHandler`](../cmaltitudehandler.md) — A block for receiving relative altitude data.
