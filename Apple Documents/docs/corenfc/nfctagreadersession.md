---
title: "NFCTagReaderSession"
path: /documentation/corenfc/nfctagreadersession
url: https://developer.apple.com/documentation/corenfc/nfctagreadersession
kind: class
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# NFCTagReaderSession

*Class*

A reader session for detecting ISO7816, ISO15693, FeliCa, and MIFARE tags.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
class NFCTagReaderSession
```

## Overview

Use NFCTagReaderSession to interact with one of the tag types listed in [`NFCTagType`](nfctagtype.md). To use this reader session, you must:

- Include the [`Near Field Communication Tag Reader Session Formats Entitlement`](../bundleresources/entitlements/com.apple.developer.nfc.readersession.formats.md) in your app.
- Provide a non-empty string for the [`NFCReaderUsageDescription`](../bundleresources/information-property-list/nfcreaderusagedescription.md) key in your app’s information property list file.

To interact with ISO 7816 tags, add the list of the application identifiers supported in your app to the [`ISO7816 application identifiers for NFC Tag Reader Session`](../bundleresources/entitlements/com.apple.developer.nfc.readersession.iso7816.select-identifiers.md) information property list key. If you include the application identifier `D2760000850101`—the identifier for the NDEF application on MIFARE DESFire tags (NFC Forum T4T tag platform)—and the reader session finds a tag matching this identifier, it sends the delegate an [`NFCISO7816Tag`](nfciso7816tag.md) tag object. To get the MIFARE DESFire tag as an [`NFCMiFareTag`](nfcmifaretag.md) object, don’t include `D2760000850101` in the application identifier list.

Only one reader session of any type can be active in the system at a time. The system puts additional sessions in a queue and processes them in first-in, first-out (FIFO) order.

> **Important**
>
>  `NFCTagReaderSession` doesn’t support selection of payment-related application IDs. In the European Union (EU), you can use [`NFCPaymentTagReaderSession`](nfcpaymenttagreadersession.md), as described in that class’s documentation.

## Topics

### Creating a Tag Reader Session

- [`init(pollingOption:delegate:queue:)`](nfctagreadersession/init(pollingoption_delegate_queue_)~afb577.md) — Creates an NFC tag reader session. *(deprecated)*
- [`NFCTagReaderSession.PollingOption`](nfctagreadersession/pollingoption.md) — Options that determine the type of tags that a reader session should detect during a polling sequence.
- [`NFCTagReaderSessionDelegate`](nfctagreadersessiondelegate-2joku.md) — A protocol that an object implements to receive callbacks sent from an NFC tag reader session.

### Connecting to a Tag

- [`connect(to:completionHandler:)`](nfctagreadersession/connect(to_completionhandler_)~c9a495.md) — Connects the reader session to a tag and activates that tag.
- [`connectedTag`](nfctagreadersession/connectedtag-3mlqu.md) — The tag connected to the reader session.

### Restarting the Polling Sequence

- [`restartPolling()`](nfctagreadersession/restartpolling().md) — Restarts the polling sequence so the reader session can discover new tags.

### Structures

- [`NFCTagReaderSession.Configuration`](nfctagreadersession/configuration.md)

### Initializers

- [`init(configuration:delegate:queue:)`](nfctagreadersession/init(configuration_delegate_queue_)-8g6tm~a3d8f5.md)
- [`init(configuration:delegate:queue:)`](nfctagreadersession/init(configuration_delegate_queue_)-soy8~03e81e.md) — Creates a new NFCTagReaderSession instance.

### Instance Methods

- [`connect(to:)`](nfctagreadersession/connect(to_)~f2cdf5.md)
- [`restartPolling(configuration:)`](nfctagreadersession/restartpolling(configuration_)~490f31.md) — Restart the polling sequence in this session to discover new tags using the provided configuration.  New tags discovered from polling will return in the subsequent `NFCTagReaderSessionDelegate.tagReaderSession(_:, didDetect:)` call. Tags...
- [`restartPolling(with:)`](nfctagreadersession/restartpolling(with_)~7148c6.md)

## Relationships

### Inherits From

- [`NFCReaderSession`](nfcreadersession-swift.class.md) — The abstract base class that represents a reader session for detecting NFC tags.

### Inherited By

- [`NFCPaymentTagReaderSession`](nfcpaymenttagreadersession.md) — A reader session that supports the use of payment tags.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NFCReaderSessionProtocol`](nfcreadersessionprotocol.md) — A general interface for interacting with a reader session.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Reader sessions

- [`NFCNDEFReaderSession`](nfcndefreadersession.md) — A reader session for detecting NFC Data Exchange Format (NDEF) tags.
- [`NFCPaymentTagReaderSession`](nfcpaymenttagreadersession.md) — A reader session that supports the use of payment tags.
- [`NFCVASReaderSession`](nfcvasreadersession.md) — A reader session for processing Value Added Service (VAS) tags.
- [`NFCReaderSession`](nfcreadersession-swift.class.md) — The abstract base class that represents a reader session for detecting NFC tags.
- [`NFCReaderSessionProtocol`](nfcreadersessionprotocol.md) — A general interface for interacting with a reader session.
- [`Near Field Communication Tag Reader Session Formats Entitlement`](../bundleresources/entitlements/com.apple.developer.nfc.readersession.formats.md) — The Near Field Communication data formats an app can read.
