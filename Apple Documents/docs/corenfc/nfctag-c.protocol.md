---
title: "NFCTag"
path: /documentation/corenfc/nfctag-c.protocol
url: https://developer.apple.com/documentation/corenfc/nfctag-c.protocol
kind: protocol
module: Core NFC
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+"
---

# NFCTag

*Protocol*

An interface for interacting with an NFC or RFID tag.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+

```occ
@protocol NFCTag <NSObject, NSSecureCoding, NSCopying>
```

## Overview

When an NFC reader session detects a tag, it returns an object that conforms to this protocol.

## Topics

### Getting Information About a Tag

- [`available`](nfctag-c.protocol/available.md) — A Boolean value that indicates whether a detected tag is available.
- [`session`](nfctag-c.protocol/session.md) — The reader session that provides the tag.

### Getting the Tag Type

- [`type`](nfctag-c.protocol/type.md) — The tag type.
- [`asNFCISO15693Tag`](nfctag-c.protocol/asnfciso15693tag.md) — Returns the tag as an ISO 15693 tag object.
- [`asNFCISO7816Tag`](nfctag-c.protocol/asnfciso7816tag.md) — Returns the tag as an ISO 7816 tag object.
- [`asNFCFeliCaTag`](nfctag-c.protocol/asnfcfelicatag.md) — Returns the tag as a FeliCa tag object.
- [`asNFCMiFareTag`](nfctag-c.protocol/asnfcmifaretag.md) — Returns the tag as a MIFARE tag object.
- [`NFCTagType`](nfctagtype.md) — Constants that identify the type of an NFC tag.

## Relationships

### Inherits From

- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

### Inherited By

- [`NFCFeliCaTag`](nfcfelicatag.md) — An interface for interacting with a FeliCa™ tag.
- [`NFCISO15693Tag`](nfciso15693tag.md) — An interface for interacting with an ISO 15693 tag.
- [`NFCISO7816Tag`](nfciso7816tag.md) — An interface for interacting with an ISO 7816 tag.
- [`NFCMiFareTag`](nfcmifaretag.md) — An interface for interacting with a MIFARE® tag.

## See Also

### Tag types

- [Creating NFC Tags from Your iPhone](creating-nfc-tags-from-your-iphone.md) — Save data to tags, and interact with them using native tag protocols.
- [`NFCISO7816Tag`](nfciso7816tag.md) — An interface for interacting with an ISO 7816 tag.
- [`NFCISO15693Tag`](nfciso15693tag.md) — An interface for interacting with an ISO 15693 tag.
- [`NFCFeliCaTag`](nfcfelicatag.md) — An interface for interacting with a FeliCa™ tag.
- [`NFCMiFareTag`](nfcmifaretag.md) — An interface for interacting with a MIFARE® tag.
- [`NFCNDEFTag`](nfcndeftag.md) — An interface for interacting with an NDEF tag.
- [`NFCTagCommandConfiguration`](nfctagcommandconfiguration.md) — A set of parameters you use to define the configuration of an NFC tag command.
