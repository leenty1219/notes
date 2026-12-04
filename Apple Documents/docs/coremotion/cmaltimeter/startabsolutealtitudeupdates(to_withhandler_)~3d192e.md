---
title: "startAbsoluteAltitudeUpdates(to:withHandler:)"
path: /documentation/coremotion/cmaltimeter/startabsolutealtitudeupdates(to:withhandler:)
url: https://developer.apple.com/documentation/coremotion/cmaltimeter/startabsolutealtitudeupdates(to:withhandler:)
kind: method
module: Core Motion
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, watchOS 8.0+"
---

# startAbsoluteAltitudeUpdates(to:withHandler:)

*Instance Method*

Starts the delivery of absolute altitude data to the specified handler.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, watchOS 8.0+

```swift
func startAbsoluteAltitudeUpdates(to queue: OperationQueue, withHandler handler: @escaping CMAbsoluteAltitudeHandler)
```

## Parameters

- `queue`: The operation queue on which to execute your handler block. The altimeter object stores a strong reference to this object. This parameter must not be `nil`.
- `handler`: The handler block to execute when new altitude data is available. This parameter must not be `nil`. For information about the format of this block, see [`CMAbsoluteAltitudeHandler`](../cmabsolutealtitudehandler.md).

## Discussion

Call [`isAbsoluteAltitudeAvailable()`](isabsolutealtitudeavailable().md) to verify that the current device supports absolute altitude updates before calling the `startAbsoluteAltitudeUpdates(to:withHandler:)` method.

> **Note**
>
>  Absolute altitude is only available on iPhone 12 and later and Apple Watch 6 or SE and later.

## See Also

### Starting and Stopping Altitude Updates

- [`stopAbsoluteAltitudeUpdates()`](stopabsolutealtitudeupdates().md) — Stops the delivery of absolute altitude data for this altimeter object.
- [`CMAbsoluteAltitudeHandler`](../cmabsolutealtitudehandler.md) — A block for receiving absolute altitude data.
- [`startRelativeAltitudeUpdates(to:withHandler:)`](startrelativealtitudeupdates(to_withhandler_)~3b24c3.md) — Starts the delivery of relative altitude data to the specified handler.
- [`stopRelativeAltitudeUpdates()`](stoprelativealtitudeupdates().md) — Stops the delivery of relative altitude data for the altimeter object.
- [`CMAltitudeHandler`](../cmaltitudehandler.md) — A block for receiving relative altitude data.
