---
title: "clock"
path: /documentation/avfoundation/avexternalsyncdevice/clock
url: https://developer.apple.com/documentation/avfoundation/avexternalsyncdevice/clock
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+"
---

# clock

*Instance Property*

A clock representing the source of time from the external sync device.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+

```swift
var clock: CMClock? { get }
```

## Discussion

This property returns `NULL` until the [`status`](status.md) reaches `AVExternalSyncDeviceStatusActiveSync`.

## See Also

### Inspecting a device

- [`productID`](productid.md) — The USB product identifier associated with the external sync device.
- [`signalCompensationDelay`](signalcompensationdelay.md) — Delay to wait before starting the frame capture.
- [`status`](status.md) — The status of the externally connected device.
- [`uuid`](uuid.md) — A unique identifier for an external sync device.
- [`vendorID`](vendorid.md) — The USB vendor identifier associated with the external sync device.
