---
title: "NFCNDEFReaderSession"
path: /documentation/corenfc/nfcndefreadersession
url: https://developer.apple.com/documentation/corenfc/nfcndefreadersession
kind: class
module: Core NFC
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+"
---

# NFCNDEFReaderSession

*Class*

A reader session for detecting NFC Data Exchange Format (NDEF) tags.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+

```swift
class NFCNDEFReaderSession
```

## Overview

As with the [`NFCReaderSession`](nfcreadersession-swift.class.md) base class, only one NFC NDEF reader session can be active in the system at a time. If you create an additional session, the system puts it in a queue and processes it in first-in, first-out (FIFO) order.

## Topics

### Creating a Session

- [`init(delegate:queue:invalidateAfterFirstRead:)`](nfcndefreadersession/init(delegate_queue_invalidateafterfirstread_)~8b0873.md) — Creates and initializes a new NFC NDEF reader session.
- [`NFCNDEFReaderSessionDelegate`](nfcndefreadersessiondelegate.md) — A protocol that an object implements to serve as an NDEF reader session delegate.

### Connecting to a Tag

- [`connect(to:completionHandler:)`](nfcndefreadersession/connect(to_completionhandler_)~c9a495.md) — Connects the reader session to a tag and activates that tag.

### Restarting the Polling Sequence

- [`restartPolling()`](nfcndefreadersession/restartpolling().md) — Restarts the polling sequence so the reader session can discover new tags.

## Relationships

### Inherits From

- [`NFCReaderSession`](nfcreadersession-swift.class.md) — The abstract base class that represents a reader session for detecting NFC tags.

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

- [`NFCTagReaderSession`](nfctagreadersession.md) — A reader session for detecting ISO7816, ISO15693, FeliCa, and MIFARE tags.
- [`NFCPaymentTagReaderSession`](nfcpaymenttagreadersession.md) — A reader session that supports the use of payment tags.
- [`NFCVASReaderSession`](nfcvasreadersession.md) — A reader session for processing Value Added Service (VAS) tags.
- [`NFCReaderSession`](nfcreadersession-swift.class.md) — The abstract base class that represents a reader session for detecting NFC tags.
- [`NFCReaderSessionProtocol`](nfcreadersessionprotocol.md) — A general interface for interacting with a reader session.
- [`Near Field Communication Tag Reader Session Formats Entitlement`](../bundleresources/entitlements/com.apple.developer.nfc.readersession.formats.md) — The Near Field Communication data formats an app can read.
