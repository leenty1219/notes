---
title: "invalidParameters"
path: /documentation/corebluetooth/cberror-swift.struct/invalidparameters
url: https://developer.apple.com/documentation/corebluetooth/cberror-swift.struct/invalidparameters
kind: property
module: Core Bluetooth
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# invalidParameters

*Type Property*

The specified parameters are invalid.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var invalidParameters: CBError.Code { get }
```

## See Also

### Error Codes

- [`unknown`](unknown.md) — An unknown error occurred.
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
- [`operationNotSupported`](operationnotsupported.md) — The operation isn’t supported.
- [`unknownDevice`](unknowndevice.md) — The device is unknown.
- [`unkownDevice`](unkowndevice.md) — A misspelled version of the unknown device error code. *(deprecated)*
