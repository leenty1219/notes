---
title: "NFCTagCommandConfiguration"
path: /documentation/corenfc/nfctagcommandconfiguration
url: https://developer.apple.com/documentation/corenfc/nfctagcommandconfiguration
kind: class
module: Core NFC
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+"
---

# NFCTagCommandConfiguration

*Class*

A set of parameters you use to define the configuration of an NFC tag command.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+

```swift
class NFCTagCommandConfiguration
```

## Topics

### Configuring a Tag Command

- [`maximumRetries`](nfctagcommandconfiguration/maximumretries.md) — The maximum number of retries.
- [`retryInterval`](nfctagcommandconfiguration/retryinterval.md) — The time between retries, in seconds.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`NFCISO15693CustomCommandConfiguration`](nfciso15693customcommandconfiguration.md)
- [`NFCISO15693ReadMultipleBlocksConfiguration`](nfciso15693readmultipleblocksconfiguration.md)

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Tag types

- [Creating NFC Tags from Your iPhone](creating-nfc-tags-from-your-iphone.md) — Save data to tags, and interact with them using native tag protocols.
- [`NFCISO7816Tag`](nfciso7816tag.md) — An interface for interacting with an ISO 7816 tag.
- [`NFCISO15693Tag`](nfciso15693tag.md) — An interface for interacting with an ISO 15693 tag.
- [`NFCFeliCaTag`](nfcfelicatag.md) — An interface for interacting with a FeliCa™ tag.
- [`NFCMiFareTag`](nfcmifaretag.md) — An interface for interacting with a MIFARE® tag.
- [`NFCNDEFTag`](nfcndeftag.md) — An interface for interacting with an NDEF tag.
- [`NFCTag`](nfctag-swift.enum.md) — An object that represents an NFC tag object.
