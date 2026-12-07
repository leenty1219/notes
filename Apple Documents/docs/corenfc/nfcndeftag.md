---
title: "NFCNDEFTag"
path: /documentation/corenfc/nfcndeftag
url: https://developer.apple.com/documentation/corenfc/nfcndeftag
kind: protocol
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# NFCNDEFTag

*Protocol*

An interface for interacting with an NDEF tag.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
protocol NFCNDEFTag : NSCopying, NSSecureCoding, NSObjectProtocol
```

## Topics

### Getting the Tag Status

- [`isAvailable`](nfcndeftag/isavailable.md) — A Boolean value that determines whether the NDEF tag is available in the current reader session.
- [`queryNDEFStatus(completionHandler:)`](nfcndeftag/queryndefstatus(completionhandler_)~9341b0.md) — Asks the reader session for the NDEF support status of the tag.
- [`NFCNDEFStatus`](nfcndefstatus.md) — Constants that indicate status for an NDEF tag.

### Reading the Tag

- [`readNDEF(completionHandler:)`](nfcndeftag/readndef(completionhandler_)~6c5cd1.md) — Retrieves an NDEF message from the tag.

### Writing to the Tag

- [`writeNDEF(_:completionHandler:)`](nfcndeftag/writendef(__completionhandler_)~7add0d.md) — Saves an NDEF message to a writable tag.
- [`writeLock(completionHandler:)`](nfcndeftag/writelock(completionhandler_)~035a5a.md) — Changes the NDEF tag status to read-only, preventing future write operations.

## Relationships

### Inherits From

- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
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
- [`NFCTag`](nfctag-swift.enum.md) — An object that represents an NFC tag object.
- [`NFCTagCommandConfiguration`](nfctagcommandconfiguration.md) — A set of parameters you use to define the configuration of an NFC tag command.
