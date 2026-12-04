---
title: "readerSession(_:didDetectNDEFs:)"
path: /documentation/corenfc/nfcndefreadersessiondelegate/readersession(_:diddetectndefs:)
url: https://developer.apple.com/documentation/corenfc/nfcndefreadersessiondelegate/readersession(_:diddetectndefs:)
kind: method
module: Core NFC
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+"
---

# readerSession(_:didDetectNDEFs:)

*Instance Method*

Tells the delegate that the session detected NFC tags with NDEF messages.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+

```swift
func readerSession(_ session: NFCNDEFReaderSession, didDetectNDEFs messages: [NFCNDEFMessage])
```

## Parameters

- `session`: The reader session calling this method.
- `messages`: An array of the NDEF messages in the order they were discovered on the tag.

## Discussion

The reader session calls this method when it detects NFC tags with NDEF messages in the polling sequence. The session restarts polling when the detected tags are no longer within reading range of the iOS device.

> **Important**
>
>  The reader session doesn’t call this method when the delegate provides the [`readerSession(_:didDetect:)`](readersession(__diddetect_)~b1f3e8.md) method.

## See Also

### Finding NDEF Messages and Tags

- [`readerSession(_:didDetect:)`](readersession(__diddetect_)~b1f3e8.md) — Tells the delegate that the session detected NFC tags with NDEF messages and enables read-write capability for the session.
