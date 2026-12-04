---
title: "NFCReaderSessionProtocol"
path: /documentation/corenfc/nfcreadersessionprotocol
url: https://developer.apple.com/documentation/corenfc/nfcreadersessionprotocol
kind: protocol
module: Core NFC
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+"
---

# NFCReaderSessionProtocol

*Protocol*

A general interface for interacting with a reader session.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+

```swift
protocol NFCReaderSessionProtocol : NSObjectProtocol
```

## Topics

### Determining Reader Session Readiness

- [`isReady`](nfcreadersessionprotocol/isready.md) — A Boolean value that indicates whether the reader session is started and ready to use.
- [`isReady`](nfcreadersessionprotocol/isready.md) — A Boolean value that indicates whether the reader session is started and ready to use.

### Managing a Reader Session

- [`begin()`](nfcreadersessionprotocol/begin().md) — Starts the reader session.
- [`invalidate()`](nfcreadersessionprotocol/invalidate().md) — Closes the reader session, which prevents it from being reused.
- [`invalidate(errorMessage:)`](nfcreadersessionprotocol/invalidate(errormessage_)~967aee.md) — Closes the reader session and displays an error message to the user.
- [`alertMessage`](nfcreadersessionprotocol/alertmessage.md) — A custom description that helps users understand how they can use NFC reader mode in your app.
- [`begin()`](nfcreadersessionprotocol/begin().md) — Starts the reader session.
- [`invalidate()`](nfcreadersessionprotocol/invalidate().md) — Closes the reader session, which prevents it from being reused.
- [`invalidate(errorMessage:)`](nfcreadersessionprotocol/invalidate(errormessage_)~967aee.md) — Closes the reader session and displays an error message to the user.
- [`alertMessage`](nfcreadersessionprotocol/alertmessage.md) — A custom description that helps users understand how they can use NFC reader mode in your app.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

### Conforming Types

- [`NFCNDEFReaderSession`](nfcndefreadersession.md) — A reader session for detecting NFC Data Exchange Format (NDEF) tags.
- [`NFCPaymentTagReaderSession`](nfcpaymenttagreadersession.md) — A reader session that supports the use of payment tags.
- [`NFCReaderSession`](nfcreadersession-swift.class.md) — The abstract base class that represents a reader session for detecting NFC tags.
- [`NFCTagReaderSession`](nfctagreadersession.md) — A reader session for detecting ISO7816, ISO15693, FeliCa, and MIFARE tags.
- [`NFCVASReaderSession`](nfcvasreadersession.md) — A reader session for processing Value Added Service (VAS) tags.

## See Also

### Reader sessions

- [`NFCNDEFReaderSession`](nfcndefreadersession.md) — A reader session for detecting NFC Data Exchange Format (NDEF) tags.
- [`NFCTagReaderSession`](nfctagreadersession.md) — A reader session for detecting ISO7816, ISO15693, FeliCa, and MIFARE tags.
- [`NFCPaymentTagReaderSession`](nfcpaymenttagreadersession.md) — A reader session that supports the use of payment tags.
- [`NFCVASReaderSession`](nfcvasreadersession.md) — A reader session for processing Value Added Service (VAS) tags.
- [`NFCReaderSession`](nfcreadersession-swift.class.md) — The abstract base class that represents a reader session for detecting NFC tags.
- [`Near Field Communication Tag Reader Session Formats Entitlement`](../bundleresources/entitlements/com.apple.developer.nfc.readersession.formats.md) — The Near Field Communication data formats an app can read.
