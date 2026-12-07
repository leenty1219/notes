---
title: "NFCFeliCaTag"
path: /documentation/corenfc/nfcfelicatag
url: https://developer.apple.com/documentation/corenfc/nfcfelicatag
kind: protocol
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# NFCFeliCaTag

*Protocol*

An interface for interacting with a FeliCa™ tag.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
protocol NFCFeliCaTag : NFCNDEFTag, __NFCTag
```

## Overview

FeliCa is a trademark of Sony Corporation.

## Topics

### Specifying System Codes

- [`ISO18092 system codes for NFC Tag Reader Session`](../bundleresources/entitlements/com.apple.developer.nfc.readersession.felica.systemcodes.md) — A list of FeliCa system codes that the app supports.

### Getting Current Information

- [`currentSystemCode`](nfcfelicatag/currentsystemcode.md) — The system code most recently selected by the reader session during a polling sequence.
- [`currentIDm`](nfcfelicatag/currentidm.md) — The manufacturer identifier for the system currently selected by the reader session.

### Polling

- [`polling(systemCode:requestCode:timeSlot:completionHandler:)`](nfcfelicatag/polling(systemcode_requestcode_timeslot_completionhandler_)~2f9b9e.md) — Sends the Polling command as defined by FeliCa card specification to the tag.
- [`PollingRequestCode`](pollingrequestcode.md) — Codes that specify the type of the data to request when polling. *(deprecated)*
- [`PollingTimeSlot`](pollingtimeslot.md) — Constants that specify the maximum number of time slots. *(deprecated)*

### Requesting Services

- [`requestService(nodeCodeList:completionHandler:)`](nfcfelicatag/requestservice(nodecodelist_completionhandler_)~3115f2.md) — Sends the Request Service command, as defined by the FeliCa card specification, to the tag.
- [`requestServiceV2(nodeCodeList:completionHandler:)`](nfcfelicatag/requestservicev2(nodecodelist_completionhandler_)~401946.md) — Sends the Request Service V2 command, as defined by the FeliCa card specification, to the tag.
- [`EncryptionId`](encryptionid.md) — Encryption identifiers indicating the type of encryption algorithm used in the response of a Request Service V2 command. *(deprecated)*

### Requesting Responses

- [`requestResponse(completionHandler:)`](nfcfelicatag/requestresponse(completionhandler_)~98ddc8.md) — Sends the Request Response command, as defined by the FeliCa card specification, to the tag.

### Requesting Specification Versions

- [`requestSpecificationVersion(completionHandler:)`](nfcfelicatag/requestspecificationversion(completionhandler_)~456061.md) — Sends the Request Specification Version command, as defined by the FeliCa card specification, to the tag.

### Requesting System Codes

- [`requestSystemCode(completionHandler:)`](nfcfelicatag/requestsystemcode(completionhandler_)~ecb420.md) — Sends the Request System Code command, as defined by the FeliCa card specification, to the tag.

### Resetting Modes

- [`resetMode(completionHandler:)`](nfcfelicatag/resetmode(completionhandler_)~9709a4.md) — Sends the Reset Mode command, as defined by the FeliCa card specification, to the tag.

### Reading and Writing Without Encryption

- [`readWithoutEncryption(serviceCodeList:blockList:completionHandler:)`](nfcfelicatag/readwithoutencryption(servicecodelist_blocklist_completionhandler_)~113475.md) — Sends the Read Without Encryption command, as defined by the FeliCa card specification, to the tag.
- [`writeWithoutEncryption(serviceCodeList:blockList:blockData:completionHandler:)`](nfcfelicatag/writewithoutencryption(servicecodelist_blocklist_blockdata_completionhandler_)~7d1961.md) — Sends the Write Without Encryption command, as defined by the FeliCa card specification, to the tag.

### Sending FeliCa Commands

- [`sendFeliCaCommand(commandPacket:completionHandler:)`](nfcfelicatag/sendfelicacommand(commandpacket_completionhandler_)~19fb20.md) — Sends the FeliCa command packet data to the tag.

### Instance Methods

- [`polling(systemCode:requestCode:timeSlot:resultHandler:)`](nfcfelicatag/polling(systemcode_requestcode_timeslot_resulthandler_)~753e80.md)
- [`readWithoutEncryption(serviceCodeList:blockList:resultHandler:)`](nfcfelicatag/readwithoutencryption(servicecodelist_blocklist_resulthandler_)~2a8db0.md)
- [`requestResponse(resultHandler:)`](nfcfelicatag/requestresponse(resulthandler_)~52a5df.md)
- [`requestService(nodeCodeList:resultHandler:)`](nfcfelicatag/requestservice(nodecodelist_resulthandler_)~6fc5a7.md)
- [`requestServiceV2(nodeCodeList:resultHandler:)`](nfcfelicatag/requestservicev2(nodecodelist_resulthandler_)~b14b8e.md)
- [`requestSpecificationVersion(resultHandler:)`](nfcfelicatag/requestspecificationversion(resulthandler_)~c61bd7.md)
- [`requestSystemCode(resultHandler:)`](nfcfelicatag/requestsystemcode(resulthandler_)~e0be09.md)
- [`resetMode(resultHandler:)`](nfcfelicatag/resetmode(resulthandler_)~030352.md)
- [`sendFeliCaCommand(commandPacket:resultHandler:)`](nfcfelicatag/sendfelicacommand(commandpacket_resulthandler_)~d89fc1.md)
- [`writeWithoutEncryption(serviceCodeList:blockList:blockData:resultHandler:)`](nfcfelicatag/writewithoutencryption(servicecodelist_blocklist_blockdata_resulthandler_)~cd0e18.md)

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
- [`NFCMiFareTag`](nfcmifaretag.md) — An interface for interacting with a MIFARE® tag.
- [`NFCNDEFTag`](nfcndeftag.md) — An interface for interacting with an NDEF tag.
- [`NFCTag`](nfctag-swift.enum.md) — An object that represents an NFC tag object.
- [`NFCTagCommandConfiguration`](nfctagcommandconfiguration.md) — A set of parameters you use to define the configuration of an NFC tag command.
