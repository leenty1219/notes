---
title: "NFCTagReaderSessionDelegate"
path: /documentation/corenfc/nfctagreadersessiondelegate-5gxiw
url: https://developer.apple.com/documentation/corenfc/nfctagreadersessiondelegate-5gxiw
kind: protocol
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# NFCTagReaderSessionDelegate

*Protocol*

A protocol that an object implements to receive callbacks sent from an NFC tag reader session.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```occ
@protocol NFCTagReaderSessionDelegate <NSObject>
```

## Topics

### Handling Session Activation

- [`tagReaderSessionDidBecomeActive:`](nfctagreadersessiondelegate-5gxiw/tagreadersessiondidbecomeactive_~cdee1b.md) — Tells the delegate that the reader session is active.

### Finding NFC Tags

- [`tagReaderSession:didDetectTags:`](nfctagreadersessiondelegate-5gxiw/tagreadersession_diddetecttags_~1b0b71.md) — Tells the delegate that the session detected NFC tags.

### Handling an Invalidated Session

- [`tagReaderSession:didInvalidateWithError:`](nfctagreadersessiondelegate-5gxiw/tagreadersession_didinvalidatewitherror_~eff955.md) — Tells the delegate the reason for invalidating a reader session.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Creating a tag reader session

- [`initWithDelegate:queue:`](nfcpaymenttagreadersession/initwithdelegate_queue_~57acea.md) — Creates a new session instance for processing NFC payment tags.
