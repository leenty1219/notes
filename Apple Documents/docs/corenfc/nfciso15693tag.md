---
title: "NFCISO15693Tag"
path: /documentation/corenfc/nfciso15693tag
url: https://developer.apple.com/documentation/corenfc/nfciso15693tag
kind: protocol
module: Core NFC
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+"
---

# NFCISO15693Tag

*Protocol*

An interface for interacting with an ISO 15693 tag.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+

```swift
protocol NFCISO15693Tag : NFCNDEFTag, __NFCTag
```

## Overview

The [`NFCTagReaderSessionDelegate`](nfctagreadersessiondelegate-2joku.md) receives an object that conforms to the [`NFCISO15693Tag`](nfciso15693tag.md) protocol when the [`NFCTagReaderSession`](nfctagreadersession.md) detects an ISO 15693-compatible tag. For the delegate to receive the tag object, your app must include the [`Near Field Communication Tag Reader Session Formats Entitlement`](../bundleresources/entitlements/com.apple.developer.nfc.readersession.formats.md).

For the reader session to read and write data to the tag, it must be available to the reader session. Use the [`isAvailable`](nfctag-swift.enum/isavailable.md) property to check the tag’s availability.

## Topics

### Getting Tag Information

- [`icManufacturerCode`](nfciso15693tag/icmanufacturercode.md) — The IC manufacturer code of the tag.
- [`icSerialNumber`](nfciso15693tag/icserialnumber.md) — The IC serial number assigned to the tag by the manufacturer.
- [`identifier`](nfciso15693tag/identifier.md) — The unique hardware identifier of the tag.

### Selecting Request Flag Options

- [`RequestFlag`](requestflag.md) — A set of bit mask options that, when combined, define the request flags to use when sending a command.

### Getting System Information

- [`getSystemInfo(requestFlags:completionHandler:)`](nfciso15693tag/getsysteminfo(requestflags_completionhandler_)~fdfd47.md) — Sends the Get System Information command (0x2B command code), as defined in the ISO 15693-3 specification, to the tag. *(deprecated)*

### Sending Single Block Commands

- [`readSingleBlock(requestFlags:blockNumber:completionHandler:)`](nfciso15693tag/readsingleblock(requestflags_blocknumber_completionhandler_)~5a8755.md) — Sends a Read Single Block command (0x20 command code), as defined in the ISO 15693-3 specification, to the tag.
- [`writeSingleBlock(requestFlags:blockNumber:dataBlock:completionHandler:)`](nfciso15693tag/writesingleblock(requestflags_blocknumber_datablock_completionhandler_)~77a340.md) — Sends the Write Single Block command (0x21 command code), as defined in the ISO 15693-3 specification, to the tag.
- [`lockBlock(requestFlags:blockNumber:completionHandler:)`](nfciso15693tag/lockblock(requestflags_blocknumber_completionhandler_)~e7d120.md) — Sends the Lock Block command (0x22 command code), as defined in the ISO 15693-3 specification, to the tag.

### Sending Multi-block Commands

- [`readMultipleBlocks(requestFlags:blockRange:completionHandler:)`](nfciso15693tag/readmultipleblocks(requestflags_blockrange_completionhandler_)~3dcf58.md) — Sends the Read Multiple Blocks command (0x23 command code), as defined in the ISO 15693-3 specification, to the tag.
- [`writeMultipleBlocks(requestFlags:blockRange:dataBlocks:completionHandler:)`](nfciso15693tag/writemultipleblocks(requestflags_blockrange_datablocks_completionhandler_)~ee3934.md) — Sends the Write Multiple Blocks command (0x24 command code), as defined in the ISO 15693-3 specification, to the tag.
- [`getMultipleBlockSecurityStatus(requestFlags:blockRange:completionHandler:)`](nfciso15693tag/getmultipleblocksecuritystatus(requestflags_blockrange_completionhandler_)~87a717.md) — Sends the Get Multiple Block Security Status command (0x2C command code), as defined in the ISO 15693-3 specification, to the tag.

### Sending Application Family Identifier Commands

- [`writeAFI(requestFlags:afi:completionHandler:)`](nfciso15693tag/writeafi(requestflags_afi_completionhandler_)~4eef9d.md) — Sends the Write AFI command (0x27 command code), as defined in the ISO 15693-3 specification, to the tag.
- [`lockAFI(requestFlags:completionHandler:)`](nfciso15693tag/lockafi(requestflags_completionhandler_)~62bb1c.md) — Sends the Lock AFI command (0x28 command code), as defined in the ISO 15693-3 specification, to the tag.

### Sending Data Storage Format Identifier Commands

- [`writeDSFID(requestFlags:dsfid:completionHandler:)`](nfciso15693tag/writedsfid(requestflags_dsfid_completionhandler_)~45b2c7.md) — Sends the Write DSFID command (0x29 command code), as defined in the ISO 15693-3 specification, to the tag.
- [`lockDFSID(requestFlags:completionHandler:)`](nfciso15693tag/lockdfsid(requestflags_completionhandler_)~f9bf6f.md) — Sends the Lock DSFID command (0x2A command code), as defined in the ISO 15693-3 specification, to the tag. *(deprecated)*

### Sending Reset to Ready Command

- [`resetToReady(requestFlags:completionHandler:)`](nfciso15693tag/resettoready(requestflags_completionhandler_)~93fe1b.md) — Sends the Reset To Ready command (0x26 command code), as defined in the ISO 15693-3 specification, to the tag.

### Sending Select Command

- [`select(requestFlags:completionHandler:)`](nfciso15693tag/select(requestflags_completionhandler_)~539f26.md) — Sends the Select command (0x25 command code), as defined in the ISO 15693-3 specification, to the tag.

### Sending Stay Quiet Command

- [`stayQuiet(completionHandler:)`](nfciso15693tag/stayquiet(completionhandler_)~25af1a.md) — Sends a Stay Quiet command (0x02 command code), as defined in the ISO 15693-3 specification, to the tag.

### Sending Custom Commands

- [`customCommand(requestFlags:customCommandCode:customRequestParameters:completionHandler:)`](nfciso15693tag/customcommand(requestflags_customcommandcode_customrequestparameters_completionhandler_)~37218e.md) — Sends a custom command (0xA0 to 0xDF command code), as defined in the ISO 15693-3 specification, to the tag.

### Sending Extended Commands

- [`extendedReadSingleBlock(requestFlags:blockNumber:completionHandler:)`](nfciso15693tag/extendedreadsingleblock(requestflags_blocknumber_completionhandler_)~68bc6d.md) — Sends the Extended Read Single Block command (0x30 command code), as defined in the NFC Forum Type 5 tag specification, to the tag.
- [`extendedWriteSingleBlock(requestFlags:blockNumber:dataBlock:completionHandler:)`](nfciso15693tag/extendedwritesingleblock(requestflags_blocknumber_datablock_completionhandler_)~3f8ea1.md) — Sends the Extended Write Single Block command (0x31 command code), as defined in the NFC Forum Type 5 tag specification, to the tag.
- [`extendedLockBlock(requestFlags:blockNumber:completionHandler:)`](nfciso15693tag/extendedlockblock(requestflags_blocknumber_completionhandler_)~152709.md) — Sends the Extended Lock Single Block command (0x32 command code), as defined in the NFC Forum Type 5 tag specification, to the tag.
- [`extendedReadMultipleBlocks(requestFlags:blockRange:completionHandler:)`](nfciso15693tag/extendedreadmultipleblocks(requestflags_blockrange_completionhandler_)~4736f5.md) — Sends the Extended Read Multiple Block command (0x33 command code), as defined in the NFC Forum Type 5 tag specification, to the tag.

### Getting Response Errors

- [`NFCISO15693TagResponseErrorKey`](nfciso15693tagresponseerrorkey.md) — A user information dictionary key indicating that a tag responded with a command error.

### Instance Methods

- [`authenticate(requestFlags:cryptoSuiteIdentifier:message:)`](nfciso15693tag/authenticate(requestflags_cryptosuiteidentifier_message_)~1f753c.md)
- [`authenticate(requestFlags:cryptoSuiteIdentifier:message:resultHandler:)`](nfciso15693tag/authenticate(requestflags_cryptosuiteidentifier_message_resulthandler_)~691d12.md)
- [`challenge(requestFlags:cryptoSuiteIdentifier:message:)`](nfciso15693tag/challenge(requestflags_cryptosuiteidentifier_message_)~800136.md)
- [`challenge(requestFlags:cryptoSuiteIdentifier:message:completionHandler:)`](nfciso15693tag/challenge(requestflags_cryptosuiteidentifier_message_completionhandler_)~214a01.md)
- [`customCommand(requestFlags:customCommandCode:customRequestParameters:resultHandler:)`](nfciso15693tag/customcommand(requestflags_customcommandcode_customrequestparameters_resulthandler_)~cbc09a.md)
- [`extendedFastReadMultipleBlocks(requestFlags:blockRange:)`](nfciso15693tag/extendedfastreadmultipleblocks(requestflags_blockrange_)~cd822c.md)
- [`extendedFastReadMultipleBlocks(requestFlags:blockRange:resultHandler:)`](nfciso15693tag/extendedfastreadmultipleblocks(requestflags_blockrange_resulthandler_)~630de3.md)
- [`extendedGetMultipleBlockSecurityStatus(requestFlags:blockRange:)`](nfciso15693tag/extendedgetmultipleblocksecuritystatus(requestflags_blockrange_)~b3ac1b.md)
- [`extendedGetMultipleBlockSecurityStatus(requestFlags:blockRange:resultHandler:)`](nfciso15693tag/extendedgetmultipleblocksecuritystatus(requestflags_blockrange_resulthandler_)~dcfff3.md)
- [`extendedReadSingleBlock(requestFlags:blockNumber:resultHandler:)`](nfciso15693tag/extendedreadsingleblock(requestflags_blocknumber_resulthandler_)~36ae5f.md)
- [`extendedWriteMultipleBlocks(requestFlags:blockRange:dataBlocks:)`](nfciso15693tag/extendedwritemultipleblocks(requestflags_blockrange_datablocks_)~e2e46b.md)
- [`extendedWriteMultipleBlocks(requestFlags:blockRange:dataBlocks:completionHandler:)`](nfciso15693tag/extendedwritemultipleblocks(requestflags_blockrange_datablocks_completionhandler_)~3741be.md)
- [`fastReadMultipleBlocks(requestFlags:blockRange:)`](nfciso15693tag/fastreadmultipleblocks(requestflags_blockrange_)~de531e.md)
- [`fastReadMultipleBlocks(requestFlags:blockRange:resultHandler:)`](nfciso15693tag/fastreadmultipleblocks(requestflags_blockrange_resulthandler_)~c3dca6.md)
- [`getSystemInfo(requestFlags:resultHandler:)`](nfciso15693tag/getsysteminfo(requestflags_resulthandler_)~b3df2e.md)
- [`keyUpdate(requestFlags:keyIdentifier:message:)`](nfciso15693tag/keyupdate(requestflags_keyidentifier_message_)~7327bf.md)
- [`keyUpdate(requestFlags:keyIdentifier:message:resultHandler:)`](nfciso15693tag/keyupdate(requestflags_keyidentifier_message_resulthandler_)~f9f598.md)
- [`lockDSFID(requestFlags:completionHandler:)`](nfciso15693tag/lockdsfid(requestflags_completionhandler_)~42d77e.md)
- [`readBuffer(requestFlags:)`](nfciso15693tag/readbuffer(requestflags_)~f74c98.md)
- [`readBuffer(requestFlags:resultHandler:)`](nfciso15693tag/readbuffer(requestflags_resulthandler_)~169f80.md)
- [`readMultipleBlock(readConfiguration:completionHandler:)`](nfciso15693tag/readmultipleblock(readconfiguration_completionhandler_)~422f25.md)
- [`readMultipleBlocks(requestFlags:blockRange:resultHandler:)`](nfciso15693tag/readmultipleblocks(requestflags_blockrange_resulthandler_)~6e7f61.md)
- [`readSingleBlock(requestFlags:blockNumber:resultHandler:)`](nfciso15693tag/readsingleblock(requestflags_blocknumber_resulthandler_)~bafb88.md)
- [`sendCustomCommand(commandConfiguration:completionHandler:)`](nfciso15693tag/sendcustomcommand(commandconfiguration_completionhandler_)~17cc20.md)
- [`sendRequest(requestFlags:commandCode:data:)`](nfciso15693tag/sendrequest(requestflags_commandcode_data_)~dd7454.md)
- [`sendRequest(requestFlags:commandCode:data:resultHandler:)`](nfciso15693tag/sendrequest(requestflags_commandcode_data_resulthandler_)~3e0d98.md)
- [`systemInfo(requestFlags:)`](nfciso15693tag/systeminfo(requestflags_)~4a0ce2.md)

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
- [`NFCFeliCaTag`](nfcfelicatag.md) — An interface for interacting with a FeliCa™ tag.
- [`NFCMiFareTag`](nfcmifaretag.md) — An interface for interacting with a MIFARE® tag.
- [`NFCNDEFTag`](nfcndeftag.md) — An interface for interacting with an NDEF tag.
- [`NFCTag`](nfctag-swift.enum.md) — An object that represents an NFC tag object.
- [`NFCTagCommandConfiguration`](nfctagcommandconfiguration.md) — A set of parameters you use to define the configuration of an NFC tag command.
