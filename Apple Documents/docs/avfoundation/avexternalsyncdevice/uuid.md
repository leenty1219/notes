---
title: "uuid"
path: /documentation/avfoundation/avexternalsyncdevice/uuid
url: https://developer.apple.com/documentation/avfoundation/avexternalsyncdevice/uuid
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+"
---

# uuid

*Instance Property*

A unique identifier for an external sync device.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+

```swift
var uuid: UUID { get }
```

## Discussion

Use this property to select a specific external sync device.

## See Also

### Inspecting a device

- [`clock`](clock.md) — A clock representing the source of time from the external sync device.
- [`productID`](productid.md) — The USB product identifier associated with the external sync device.
- [`signalCompensationDelay`](signalcompensationdelay.md) — Delay to wait before starting the frame capture.
- [`status`](status.md) — The status of the externally connected device.
- [`vendorID`](vendorid.md) — The USB vendor identifier associated with the external sync device.
