---
title: "vendorID"
path: /documentation/avfoundation/avexternalsyncdevice/vendorid
url: https://developer.apple.com/documentation/avfoundation/avexternalsyncdevice/vendorid
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+"
---

# vendorID

*Instance Property*

The USB vendor identifier associated with the external sync device.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+

```swift
var vendorID: UInt32 { get }
```

## Discussion

This `UInt32` value is provided by the hardware vendor, and returns 0 if not available.

## See Also

### Inspecting a device

- [`clock`](clock.md) — A clock representing the source of time from the external sync device.
- [`productID`](productid.md) — The USB product identifier associated with the external sync device.
- [`signalCompensationDelay`](signalcompensationdelay.md) — Delay to wait before starting the frame capture.
- [`status`](status.md) — The status of the externally connected device.
- [`uuid`](uuid.md) — A unique identifier for an external sync device.
