---
title: "operationNotSupported"
path: /documentation/corebluetooth/cberror-swift.struct/operationnotsupported
url: https://developer.apple.com/documentation/corebluetooth/cberror-swift.struct/operationnotsupported
kind: property
module: Core Bluetooth
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+"
---

# operationNotSupported

*Type Property*

The operation isn’t supported.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+

```swift
static var operationNotSupported: CBError.Code { get }
```

## See Also

### Error Codes

- [`unknown`](unknown.md) — An unknown error occurred.
- [`invalidParameters`](invalidparameters.md) — The specified parameters are invalid.
- [`invalidHandle`](invalidhandle.md) — The specified attribute handle is invalid.
- [`notConnected`](notconnected.md) — The device isn’t currently connected.
- [`outOfSpace`](outofspace.md) — The device has run out of space to complete the intended operation.
- [`operationCancelled`](operationcancelled.md) — The error represents a canceled operation.
- [`connectionTimeout`](connectiontimeout.md) — The connection timed out.
- [`peripheralDisconnected`](peripheraldisconnected.md) — The peripheral disconnected.
- [`uuidNotAllowed`](uuidnotallowed.md) — The specified UUID isn’t permitted.
- [`alreadyAdvertising`](alreadyadvertising.md) — The peripheral is already advertising.
- [`connectionFailed`](connectionfailed.md) — The connection failed.
- [`connectionLimitReached`](connectionlimitreached.md) — The device already has the maximum number of connections.
- [`unknownDevice`](unknowndevice.md) — The device is unknown.
- [`unkownDevice`](unkowndevice.md) — A misspelled version of the unknown device error code. *(deprecated)*
