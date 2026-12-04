---
title: "CBError"
path: /documentation/corebluetooth/cberror-swift.struct
url: https://developer.apple.com/documentation/corebluetooth/cberror-swift.struct
kind: struct
module: Core Bluetooth
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+"
---

# CBError

*Structure*

An error that Core Bluetooth returns during Bluetooth transactions.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+

```swift
struct CBError
```

## Topics

### Error Codes

- [`unknown`](cberror-swift.struct/unknown.md) — An unknown error occurred.
- [`invalidParameters`](cberror-swift.struct/invalidparameters.md) — The specified parameters are invalid.
- [`invalidHandle`](cberror-swift.struct/invalidhandle.md) — The specified attribute handle is invalid.
- [`notConnected`](cberror-swift.struct/notconnected.md) — The device isn’t currently connected.
- [`outOfSpace`](cberror-swift.struct/outofspace.md) — The device has run out of space to complete the intended operation.
- [`operationCancelled`](cberror-swift.struct/operationcancelled.md) — The error represents a canceled operation.
- [`connectionTimeout`](cberror-swift.struct/connectiontimeout.md) — The connection timed out.
- [`peripheralDisconnected`](cberror-swift.struct/peripheraldisconnected.md) — The peripheral disconnected.
- [`uuidNotAllowed`](cberror-swift.struct/uuidnotallowed.md) — The specified UUID isn’t permitted.
- [`alreadyAdvertising`](cberror-swift.struct/alreadyadvertising.md) — The peripheral is already advertising.
- [`connectionFailed`](cberror-swift.struct/connectionfailed.md) — The connection failed.
- [`connectionLimitReached`](cberror-swift.struct/connectionlimitreached.md) — The device already has the maximum number of connections.
- [`operationNotSupported`](cberror-swift.struct/operationnotsupported.md) — The operation isn’t supported.
- [`unknownDevice`](cberror-swift.struct/unknowndevice.md) — The device is unknown.
- [`unkownDevice`](cberror-swift.struct/unkowndevice.md) — A misspelled version of the unknown device error code. *(deprecated)*

### Type Properties

- [`encryptionTimedOut`](cberror-swift.struct/encryptiontimedout.md)
- [`leGattExceededBackgroundNotificationLimit`](cberror-swift.struct/legattexceededbackgroundnotificationlimit.md)
- [`leGattNearBackgroundNotificationLimit`](cberror-swift.struct/legattnearbackgroundnotificationlimit.md)
- [`peerRemovedPairingInformation`](cberror-swift.struct/peerremovedpairinginformation.md)
- [`tooManyLEPairedDevices`](cberror-swift.struct/toomanylepaireddevices.md)
- [`channelSoundingConfigurationFailed`](cberror-swift.struct/channelsoundingconfigurationfailed.md)
- [`channelSoundingProcedureFailed`](cberror-swift.struct/channelsoundingprocedurefailed.md)
- [`errorDomain`](cberror-swift.struct/errordomain.md)

### Enumerations

- [`CBError.Code`](cberror-swift.struct/code.md) — The codes for errors that Core Bluetooth returns during Bluetooth transactions.

## Relationships

### Conforms To

- [`CustomNSError`](../foundation/customnserror.md) — A specialized error that provides a domain, error code, and user-info dictionary.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Error`](../swift/error.md) — A type representing an error value that can be thrown.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Errors

- [`CBErrorDomain`](cberrordomain.md) — The domain for Core Bluetooth errors.
- [`CBError.Code`](cberror-swift.struct/code.md) — The codes for errors that Core Bluetooth returns during Bluetooth transactions.
- [`CBATTError`](cbatterror-swift.struct.md) — An error that Core Bluetooth returns while using Attribute Protocol (ATT).
- [`CBATTErrorDomain`](cbatterrordomain.md) — The domain for Core Bluetooth ATT errors.
- [`CBATTError.Code`](cbatterror-swift.struct/code.md) — The possible errors returned by a GATT server (a remote peripheral) during Bluetooth low energy ATT transactions.
- [`CBATTError`](cbatterror-swift.struct.md) — An error that Core Bluetooth returns while using Attribute Protocol (ATT).
