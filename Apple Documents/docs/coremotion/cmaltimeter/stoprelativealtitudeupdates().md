---
title: "stopRelativeAltitudeUpdates()"
path: /documentation/coremotion/cmaltimeter/stoprelativealtitudeupdates()
url: https://developer.apple.com/documentation/coremotion/cmaltimeter/stoprelativealtitudeupdates()
kind: method
module: Core Motion
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, watchOS 2.0+"
---

# stopRelativeAltitudeUpdates()

*Instance Method*

Stops the delivery of relative altitude data for the altimeter object.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, watchOS 2.0+

```swift
func stopRelativeAltitudeUpdates()
```

## Discussion

Calling this method ends the delivery of relative altitude events and releases the references to the operation queue and block that you specified in the [`startRelativeAltitudeUpdates(to:withHandler:)`](startrelativealtitudeupdates(to_withhandler_)~3b24c3.md) method. If you haven’t started delivering data, or if you’ve already called [`stopRelativeAltitudeUpdates()`](stoprelativealtitudeupdates().md), this method does nothing.

## See Also

### Starting and Stopping Altitude Updates

- [`startAbsoluteAltitudeUpdates(to:withHandler:)`](startabsolutealtitudeupdates(to_withhandler_)~3d192e.md) — Starts the delivery of absolute altitude data to the specified handler.
- [`stopAbsoluteAltitudeUpdates()`](stopabsolutealtitudeupdates().md) — Stops the delivery of absolute altitude data for this altimeter object.
- [`CMAbsoluteAltitudeHandler`](../cmabsolutealtitudehandler.md) — A block for receiving absolute altitude data.
- [`startRelativeAltitudeUpdates(to:withHandler:)`](startrelativealtitudeupdates(to_withhandler_)~3b24c3.md) — Starts the delivery of relative altitude data to the specified handler.
- [`CMAltitudeHandler`](../cmaltitudehandler.md) — A block for receiving relative altitude data.
