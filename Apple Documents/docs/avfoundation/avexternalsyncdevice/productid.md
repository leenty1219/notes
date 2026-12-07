---
title: "productID"
path: /documentation/avfoundation/avexternalsyncdevice/productid
url: https://developer.apple.com/documentation/avfoundation/avexternalsyncdevice/productid
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+"
---

# productID

*Instance Property*

The USB product identifier associated with the external sync device.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+

```swift
var productID: UInt32 { get }
```

## Discussion

This `UInt32` value comes from the hardware vendor, and returns 0 if not available. Use this value in conjunction with the [`vendorID`](vendorid.md) to determine a specific product.

## See Also

### Inspecting a device

- [`clock`](clock.md) — A clock representing the source of time from the external sync device.
- [`signalCompensationDelay`](signalcompensationdelay.md) — Delay to wait before starting the frame capture.
- [`status`](status.md) — The status of the externally connected device.
- [`uuid`](uuid.md) — A unique identifier for an external sync device.
- [`vendorID`](vendorid.md) — The USB vendor identifier associated with the external sync device.
