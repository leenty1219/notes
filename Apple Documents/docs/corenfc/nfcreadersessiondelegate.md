---
title: "NFCReaderSessionDelegate"
path: /documentation/corenfc/nfcreadersessiondelegate
url: https://developer.apple.com/documentation/corenfc/nfcreadersessiondelegate
kind: protocol
module: Core NFC
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+"
---

# NFCReaderSessionDelegate

*Protocol*

A collection of callbacks that provide information about the status of an NFC reader session.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+

```occ
@protocol NFCReaderSessionDelegate <NSObject>
```

## Topics

### Getting the Status of a Reader Session

- [`readerSession:didDetectTags:`](nfcreadersessiondelegate/readersession_diddetecttags_~2c1dff.md) — Provides an array of tags detected by the reader session.
- [`readerSession:didInvalidateWithError:`](nfcreadersessiondelegate/readersession_didinvalidatewitherror_~5a1007.md) — Provides information about the error that invalidated the reader session.
- [`readerSessionDidBecomeActive:`](nfcreadersessiondelegate/readersessiondidbecomeactive_~1717ac.md) — Tells you when radio-frequency polling is enabled and the reader session has become active and is scanning for tags.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Reader sessions

- [`NFCNDEFReaderSession`](nfcndefreadersession.md) — A reader session for detecting NFC Data Exchange Format (NDEF) tags.
- [`NFCTagReaderSession`](nfctagreadersession.md) — A reader session for detecting ISO7816, ISO15693, FeliCa, and MIFARE tags.
- [`NFCPaymentTagReaderSession`](nfcpaymenttagreadersession.md) — A reader session that supports the use of payment tags.
- [`NFCVASReaderSession`](nfcvasreadersession.md) — A reader session for processing Value Added Service (VAS) tags.
- [`NFCReaderSession`](nfcreadersession-swift.class.md) — The abstract base class that represents a reader session for detecting NFC tags.
- [`NFCReaderSessionProtocol`](nfcreadersessionprotocol.md) — A general interface for interacting with a reader session.
- [`Near Field Communication Tag Reader Session Formats Entitlement`](../bundleresources/entitlements/com.apple.developer.nfc.readersession.formats.md) — The Near Field Communication data formats an app can read.
