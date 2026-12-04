---
title: "NFCNDEFReaderSessionDelegate"
path: /documentation/corenfc/nfcndefreadersessiondelegate
url: https://developer.apple.com/documentation/corenfc/nfcndefreadersessiondelegate
kind: protocol
module: Core NFC
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+"
---

# NFCNDEFReaderSessionDelegate

*Protocol*

A protocol that an object implements to serve as an NDEF reader session delegate.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+

```swift
protocol NFCNDEFReaderSessionDelegate : NSObjectProtocol
```

## Topics

### Handling Session Activation

- [`readerSessionDidBecomeActive(_:)`](nfcndefreadersessiondelegate/readersessiondidbecomeactive(__)~981ebb.md) — Tells the delegate that the reader session is active.

### Finding NDEF Messages and Tags

- [`readerSession(_:didDetectNDEFs:)`](nfcndefreadersessiondelegate/readersession(__diddetectndefs_)~018ae4.md) — Tells the delegate that the session detected NFC tags with NDEF messages.
- [`readerSession(_:didDetect:)`](nfcndefreadersessiondelegate/readersession(__diddetect_)~b1f3e8.md) — Tells the delegate that the session detected NFC tags with NDEF messages and enables read-write capability for the session.

### Handling an Invalidated Session

- [`readerSession(_:didInvalidateWithError:)`](nfcndefreadersessiondelegate/readersession(__didinvalidatewitherror_)~c1a13f.md) — Tells the delegate the reason for invalidating a reader session.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Creating a Session

- [`init(delegate:queue:invalidateAfterFirstRead:)`](nfcndefreadersession/init(delegate_queue_invalidateafterfirstread_)~8b0873.md) — Creates and initializes a new NFC NDEF reader session.
