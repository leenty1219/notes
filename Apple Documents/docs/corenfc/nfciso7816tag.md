---
title: "NFCISO7816Tag"
path: /documentation/corenfc/nfciso7816tag
url: https://developer.apple.com/documentation/corenfc/nfciso7816tag
kind: protocol
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# NFCISO7816Tag

*Protocol*

An interface for interacting with an ISO 7816 tag.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
protocol NFCISO7816Tag : NFCNDEFTag, __NFCTag
```

## Overview

The [`NFCTagReaderSessionDelegate`](nfctagreadersessiondelegate-2joku.md) receives an object that conforms to the [`NFCISO7816Tag`](nfciso7816tag.md) protocol when the [`NFCTagReaderSession`](nfctagreadersession.md) detects an ISO 7816-compatible tag. For the delegate to receive the tag object, your app must include:

- The [`Near Field Communication Tag Reader Session Formats Entitlement`](../bundleresources/entitlements/com.apple.developer.nfc.readersession.formats.md).
- A list of supported application identifiers in the [`ISO7816 application identifiers for NFC Tag Reader Session`](../bundleresources/entitlements/com.apple.developer.nfc.readersession.iso7816.select-identifiers.md)_ _information property list key.

When the session discovers a compatible ISO 7816 tag, the session performs a `SELECT` command for each application identifier provided in [`ISO7816 application identifiers for NFC Tag Reader Session`](../bundleresources/entitlements/com.apple.developer.nfc.readersession.iso7816.select-identifiers.md). The `SELECT` command searches for the identifiers in the order in which they appear in the array. The session calls the [`tagReaderSession:didDetectTags:`](nfctagreadersessiondelegate-5gxiw/tagreadersession_diddetecttags_~1b0b71.md) delegate method after the first successful `SELECT` command. The [`initialSelectedAID`](nfciso7816tag/initialselectedaid.md) property of the found tag contains the selected identifier.

For the reader session to read and write data to the tag, it must be available to the reader session. Use the [`isAvailable`](nfctag-swift.enum/isavailable.md) property to check the tag’s availability.

## Topics

### Specifying Application Identifiers

- [`ISO7816 application identifiers for NFC Tag Reader Session`](../bundleresources/entitlements/com.apple.developer.nfc.readersession.iso7816.select-identifiers.md) — A list of application identifiers that the app supports.

### Getting Tag Information

- [`initialSelectedAID`](nfciso7816tag/initialselectedaid.md) — A hexadecimal string of the application identifier for the tag selected by the reader session when discovering new tags.
- [`identifier`](nfciso7816tag/identifier.md) — The unique hardware identifier of the tag.
- [`historicalBytes`](nfciso7816tag/historicalbytes.md) — The historical bytes extracted from the Type A Answer To Select response.
- [`applicationData`](nfciso7816tag/applicationdata.md) — The application data bytes extracted from the Type B Answer To Request response.
- [`proprietaryApplicationDataCoding`](nfciso7816tag/proprietaryapplicationdatacoding.md) — A Boolean value that indicates whether the application data follows proprietary data coding.

### Sending a Command

- [`sendCommand(apdu:resultHandler:)`](nfciso7816tag/sendcommand(apdu_resulthandler_)~6b5c17.md) — Sends an application protocol data unit (APDU) to the tag and receives a response APDU.
- [`sendCommand(apdu:completionHandler:)`](nfciso7816tag/sendcommand(apdu_completionhandler_)~480428.md) — Sends an application protocol data unit (APDU) to the tag and receives a response APDU.
- [`NFCISO7816APDU`](nfciso7816apdu.md) — An object representing an ISO 7816 application protocol data unit (APDU).
- [`NFCISO7816ResponseAPDU`](nfciso7816responseapdu.md) — An object containing the response from the tag.

### Instance Properties

- [`supportsPACE`](nfciso7816tag/supportspace.md)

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
- [`NFCISO15693Tag`](nfciso15693tag.md) — An interface for interacting with an ISO 15693 tag.
- [`NFCFeliCaTag`](nfcfelicatag.md) — An interface for interacting with a FeliCa™ tag.
- [`NFCMiFareTag`](nfcmifaretag.md) — An interface for interacting with a MIFARE® tag.
- [`NFCNDEFTag`](nfcndeftag.md) — An interface for interacting with an NDEF tag.
- [`NFCTag`](nfctag-swift.enum.md) — An object that represents an NFC tag object.
- [`NFCTagCommandConfiguration`](nfctagcommandconfiguration.md) — A set of parameters you use to define the configuration of an NFC tag command.
