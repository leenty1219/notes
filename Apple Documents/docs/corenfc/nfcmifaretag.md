---
title: "NFCMiFareTag"
path: /documentation/corenfc/nfcmifaretag
url: https://developer.apple.com/documentation/corenfc/nfcmifaretag
kind: protocol
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# NFCMiFareTag

*Protocol*

An interface for interacting with a MIFARE® tag.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
protocol NFCMiFareTag : NFCNDEFTag, __NFCTag
```

## Overview

The [`NFCTagReaderSessionDelegate`](nfctagreadersessiondelegate-2joku.md) receives an object that conforms to the [`NFCMiFareTag`](nfcmifaretag.md) protocol when the [`NFCTagReaderSession`](nfctagreadersession.md) detects a compatible tag. However, if you include the application identifier `D2760000850101`—the identifier for the NDEF application on MIFARE® DESFire® tags (NFC Forum T4T tag platform)—in the [`ISO7816 application identifiers for NFC Tag Reader Session`](../bundleresources/entitlements/com.apple.developer.nfc.readersession.iso7816.select-identifiers.md) array of your `Info.plist` file, the reader session sends the delegate an [`NFCISO7816Tag`](nfciso7816tag.md) object when it finds a tag matching the identifier. To receive the MIFARE DESFire tag as an [`NFCMiFareTag`](nfcmifaretag.md) object, don’t include `D2760000850101` in the array.

For the delegate to receive the tag object, your app must include the [`Near Field Communication Tag Reader Session Formats Entitlement`](../bundleresources/entitlements/com.apple.developer.nfc.readersession.formats.md).

For the reader session to read and write data to the tag, it must be available to the reader session. Use the [`isAvailable`](nfctag-swift.enum/isavailable.md) property to check the tag’s availability.

MIFARE, MIFARE DESFire, MIFARE Ultralight, and MIFARE Plus are registered trademarks of NXP B.V.

## Topics

### Getting Tag Information

- [`mifareFamily`](nfcmifaretag/mifarefamily.md) — The MIFARE product family identifier for the tag.
- [`NFCMiFareFamily`](nfcmifarefamily.md) — Identifiers for the MIFARE product families.
- [`identifier`](nfcmifaretag/identifier.md) — The unique hardware identifier of the tag.
- [`historicalBytes`](nfcmifaretag/historicalbytes.md) — The historical bytes extracted from an Answer To Select response.

### Sending Commands

- [`sendMiFareCommand(commandPacket:completionHandler:)`](nfcmifaretag/sendmifarecommand(commandpacket_completionhandler_)~61a165.md) — Sends a native MIFARE command to the tag.
- [`sendMiFareISO7816Command(_:completionHandler:)`](nfcmifaretag/sendmifareiso7816command(__completionhandler_)~8ae2e2.md) — Sends an ISO 7816 command APDU to the tag and receives a response APDU.

### Instance Methods

- [`sendMiFareCommand(commandPacket:resultHandler:)`](nfcmifaretag/sendmifarecommand(commandpacket_resulthandler_)~5ac0a5.md)
- [`sendMiFareISO7816Command(_:resultHandler:)`](nfcmifaretag/sendmifareiso7816command(__resulthandler_)~ef515b.md)

## Relationships

### Inherits From

- [`NFCNDEFTag`](nfcndeftag.md) — An interface for interacting with an NDEF tag.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### Tag types

- [Creating NFC Tags from Your iPhone](creating-nfc-tags-from-your-iphone.md) — Save data to tags, and interact with them using native tag protocols.
- [`NFCISO7816Tag`](nfciso7816tag.md) — An interface for interacting with an ISO 7816 tag.
- [`NFCISO15693Tag`](nfciso15693tag.md) — An interface for interacting with an ISO 15693 tag.
- [`NFCFeliCaTag`](nfcfelicatag.md) — An interface for interacting with a FeliCa™ tag.
- [`NFCNDEFTag`](nfcndeftag.md) — An interface for interacting with an NDEF tag.
- [`NFCTag`](nfctag-swift.enum.md) — An object that represents an NFC tag object.
- [`NFCTagCommandConfiguration`](nfctagcommandconfiguration.md) — A set of parameters you use to define the configuration of an NFC tag command.
