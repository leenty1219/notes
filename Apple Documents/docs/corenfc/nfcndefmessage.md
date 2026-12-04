---
title: "NFCNDEFMessage"
path: /documentation/corenfc/nfcndefmessage
url: https://developer.apple.com/documentation/corenfc/nfcndefmessage
kind: class
module: Core NFC
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+"
---

# NFCNDEFMessage

*Class*

An NFC NDEF message consisting of an array of payload records.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+

```swift
class NFCNDEFMessage
```

## Topics

### Creating an NDEF Message

- [`init(records:)`](nfcndefmessage/init(records_)~6fabd8.md) — Creates an NDEF message with the specified records.
- [`init(data:)`](nfcndefmessage/init(data_)~bd64cf.md) — Creates an NDEF message from raw data representing the message.

### Accessing NDEF Records

- [`records`](nfcndefmessage/records.md) — An array of records for the message.

### Getting the Message Length

- [`length`](nfcndefmessage/length.md) — The length, in bytes, of the NDEF message when stored on an NFC tag.

### Initializers

- [`init(NDEFRecords:)`](nfcndefmessage/init(ndefrecords_)~07df97.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### NDEF messages and payloads

- [`NFCNDEFPayload`](nfcndefpayload.md) — A payload record in an NFC NDEF message.
