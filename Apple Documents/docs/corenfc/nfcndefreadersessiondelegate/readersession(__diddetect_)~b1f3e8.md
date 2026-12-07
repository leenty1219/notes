---
title: "readerSession(_:didDetect:)"
path: /documentation/corenfc/nfcndefreadersessiondelegate/readersession(_:diddetect:)
url: https://developer.apple.com/documentation/corenfc/nfcndefreadersessiondelegate/readersession(_:diddetect:)
kind: method
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# readerSession(_:didDetect:)

*Instance Method*

Tells the delegate that the session detected NFC tags with NDEF messages and enables read-write capability for the session.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
optional func readerSession(_ session: NFCNDEFReaderSession, didDetect tags: [any NFCNDEFTag])
```

## See Also

### Finding NDEF Messages and Tags

- [`readerSession(_:didDetectNDEFs:)`](readersession(__diddetectndefs_)~018ae4.md) — Tells the delegate that the session detected NFC tags with NDEF messages.
