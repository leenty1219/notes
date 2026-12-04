---
title: "NFCTagReaderSessionDelegate"
path: /documentation/corenfc/nfctagreadersessiondelegate-2joku
url: https://developer.apple.com/documentation/corenfc/nfctagreadersessiondelegate-2joku
kind: protocol
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+"
---

# NFCTagReaderSessionDelegate

*Protocol*

A protocol that an object implements to receive callbacks sent from an NFC tag reader session.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+

```swift
protocol NFCTagReaderSessionDelegate : NSObjectProtocol
```

## Topics

### Handling Session Activation

- [`tagReaderSessionDidBecomeActive(_:)`](nfctagreadersessiondelegate-2joku/tagreadersessiondidbecomeactive(__)~1d92be.md) — Tells the delegate that the reader session is active.

### Finding NFC Tags

- [`tagReaderSession(_:didDetect:)`](nfctagreadersessiondelegate-2joku/tagreadersession(__diddetect_)~085e2f.md) — Tells the delegate that the session detected NFC tags.

### Handling an Invalidated Session

- [`tagReaderSession(_:didInvalidateWithError:)`](nfctagreadersessiondelegate-2joku/tagreadersession(__didinvalidatewitherror_)~19b148.md) — Tells the delegate the reason for invalidating a reader session.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Creating a tag reader session

- [`init(delegate:queue:)`](nfcpaymenttagreadersession/init(delegate_queue_)~7a8c2a.md) — Creates a new session instance for processing NFC payment tags.
