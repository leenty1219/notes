---
title: "NFCNDEFPayload"
path: /documentation/corenfc/nfcndefpayload
url: https://developer.apple.com/documentation/corenfc/nfcndefpayload
kind: class
module: Core NFC
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+"
---

# NFCNDEFPayload

*Class*

A payload record in an NFC NDEF message.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+

```swift
class NFCNDEFPayload
```

## Mentioned in

- [Adding Support for Background Tag Reading](adding-support-for-background-tag-reading.md)

## Overview

An NDEF message payload consists of the Type Name Format field (as defined by the NDEF specification), type, identifier, and data.

## Topics

### Creating a Payload Record

- [`wellKnownTypeURIPayload(url:)`](nfcndefpayload/wellknowntypeuripayload(url_)~df1345.md) — Creates a payload record with a URI specified as a URL.
- [`wellKnownTypeURIPayload(string:)`](nfcndefpayload/wellknowntypeuripayload(string_)~9bf6fe.md) — Creates a payload record with a URI specified as a string.
- [`wellKnownTypeTextPayload(string:locale:)`](nfcndefpayload/wellknowntypetextpayload(string_locale_)~2511d6.md) — Creates a payload record with text.
- [`init(format:type:identifier:payload:)`](nfcndefpayload/init(format_type_identifier_payload_)~082045.md) — Creates a payload record with the specified format, type, identifier, and payload data.
- [`init(format:type:identifier:payload:chunkSize:)`](nfcndefpayload/init(format_type_identifier_payload_chunksize_)~3c288f.md) — Creates a payload record with the specified format, type, identifier, payload data, and data chunk size.
- [`wellKnowTypeTextPayload(string:locale:)`](nfcndefpayload/wellknowtypetextpayload(string_locale_)~c71c3a.md) — Creates a payload record with text. *(deprecated)*

### Getting Information About a Payload Record

- [`identifier`](nfcndefpayload/identifier.md) — The identifier of the payload, as defined by the NDEF specification.
- [`payload`](nfcndefpayload/payload.md) — The payload, as defined by the NDEF specification.
- [`type`](nfcndefpayload/type.md) — The type of the payload, as defined by the NDEF specification.
- [`typeNameFormat`](nfcndefpayload/typenameformat.md) — The Type Name Format field of the payload, as defined by the NDEF specification.
- [`NFCTypeNameFormat`](nfctypenameformat.md) — The Type Name Format values that specify the content type for the payload data in an NFC NDEF message.

### Getting the URI from a Payload Record

- [`wellKnownTypeURIPayload()`](nfcndefpayload/wellknowntypeuripayload().md) — Returns the URL of a valid Well Known Type URI payload.

### Getting Text from a Payload Record

- [`wellKnownTypeTextPayload()`](nfcndefpayload/wellknowntypetextpayload().md) — Returns the text and locale of a valid Well Known Type Text payload.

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

- [`NFCNDEFMessage`](nfcndefmessage.md) — An NFC NDEF message consisting of an array of payload records.
