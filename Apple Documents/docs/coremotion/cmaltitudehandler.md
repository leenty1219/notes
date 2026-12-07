---
title: "CMAltitudeHandler"
path: /documentation/coremotion/cmaltitudehandler
url: https://developer.apple.com/documentation/coremotion/cmaltitudehandler
kind: typealias
module: Core Motion
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, watchOS 2.0+"
---

# CMAltitudeHandler

*Type Alias*

A block for receiving relative altitude data.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, watchOS 2.0+

```swift
typealias CMAltitudeHandler = (CMAltitudeData?, (any Error)?) -> Void
```

## Parameters

- `altitudeData`: The relative change in altitude data. If there’s an error generating the data, this parameter is `nil`.
- `error`: The error object. Returns `nil` if the altimeter successfully delivers the altitude data. When an error occurs, you can use the information in the provided object to recover the data or to alert the user.

## Discussion

You pass a block of this type to the altimeter object’s [`startRelativeAltitudeUpdates(to:withHandler:)`](cmaltimeter/startrelativealtitudeupdates(to_withhandler_)~3b24c3.md) method when starting the delivery of altitude data.

## See Also

### Starting and Stopping Altitude Updates

- [`startAbsoluteAltitudeUpdates(to:withHandler:)`](cmaltimeter/startabsolutealtitudeupdates(to_withhandler_)~3d192e.md) — Starts the delivery of absolute altitude data to the specified handler.
- [`stopAbsoluteAltitudeUpdates()`](cmaltimeter/stopabsolutealtitudeupdates().md) — Stops the delivery of absolute altitude data for this altimeter object.
- [`CMAbsoluteAltitudeHandler`](cmabsolutealtitudehandler.md) — A block for receiving absolute altitude data.
- [`startRelativeAltitudeUpdates(to:withHandler:)`](cmaltimeter/startrelativealtitudeupdates(to_withhandler_)~3b24c3.md) — Starts the delivery of relative altitude data to the specified handler.
- [`stopRelativeAltitudeUpdates()`](cmaltimeter/stoprelativealtitudeupdates().md) — Stops the delivery of relative altitude data for the altimeter object.
