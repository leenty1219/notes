---
title: "CBError.Code"
path: /documentation/corebluetooth/cberror-swift.struct/code
url: https://developer.apple.com/documentation/corebluetooth/cberror-swift.struct/code
kind: enum
module: Core Bluetooth
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+"
---

# CBError.Code

*Enumeration*

The codes for errors that Core Bluetooth returns during Bluetooth transactions.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+

```swift
enum Code
```

## Topics

### Error Codes

- [`CBError.Code.unknown`](code/unknown.md) — An unknown error occurred.
- [`CBError.Code.invalidParameters`](code/invalidparameters.md) — The specified parameters are invalid.
- [`CBError.Code.invalidHandle`](code/invalidhandle.md) — The specified attribute handle is invalid.
- [`CBError.Code.notConnected`](code/notconnected.md) — The device isn’t currently connected.
- [`CBError.Code.outOfSpace`](code/outofspace.md) — The device has run out of space to complete the intended operation.
- [`CBError.Code.operationCancelled`](code/operationcancelled.md) — The error represents a canceled operation.
- [`CBError.Code.connectionTimeout`](code/connectiontimeout.md) — The connection timed out.
- [`CBError.Code.peripheralDisconnected`](code/peripheraldisconnected.md) — The peripheral disconnected.
- [`CBError.Code.uuidNotAllowed`](code/uuidnotallowed.md) — The specified UUID isn’t permitted.
- [`CBError.Code.alreadyAdvertising`](code/alreadyadvertising.md) — The peripheral is already advertising.
- [`CBError.Code.connectionFailed`](code/connectionfailed.md) — The connection failed.
- [`CBError.Code.connectionLimitReached`](code/connectionlimitreached.md) — The device already has the maximum number of connections.
- [`CBError.Code.operationNotSupported`](code/operationnotsupported.md) — The operation isn’t supported.
- [`unknownDevice`](code/unknowndevice.md) — The device is unknown.
- [`CBError.Code.unkownDevice`](code/unkowndevice.md) — A misspelled version of the unknown device error code. *(deprecated)*

### Enumeration Cases

- [`CBError.Code.channelSoundingConfigurationFailed`](code/channelsoundingconfigurationfailed.md)
- [`CBError.Code.channelSoundingProcedureFailed`](code/channelsoundingprocedurefailed.md)
- [`CBError.Code.encryptionTimedOut`](code/encryptiontimedout.md)
- [`CBError.Code.leGattExceededBackgroundNotificationLimit`](code/legattexceededbackgroundnotificationlimit.md)
- [`CBError.Code.leGattNearBackgroundNotificationLimit`](code/legattnearbackgroundnotificationlimit.md)
- [`CBError.Code.peerRemovedPairingInformation`](code/peerremovedpairinginformation.md)
- [`CBError.Code.tooManyLEPairedDevices`](code/toomanylepaireddevices.md)

### Initializers

- [`init(rawValue:)`](code/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Errors

- [`CBError`](../cberror-swift.struct.md) — An error that Core Bluetooth returns during Bluetooth transactions.
- [`CBErrorDomain`](../cberrordomain.md) — The domain for Core Bluetooth errors.
- [`CBATTError`](../cbatterror-swift.struct.md) — An error that Core Bluetooth returns while using Attribute Protocol (ATT).
- [`CBATTErrorDomain`](../cbatterrordomain.md) — The domain for Core Bluetooth ATT errors.
- [`CBATTError.Code`](../cbatterror-swift.struct/code.md) — The possible errors returned by a GATT server (a remote peripheral) during Bluetooth low energy ATT transactions.
- [`CBATTError`](../cbatterror-swift.struct.md) — An error that Core Bluetooth returns while using Attribute Protocol (ATT).
