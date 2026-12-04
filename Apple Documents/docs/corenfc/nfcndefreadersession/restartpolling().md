---
title: "restartPolling()"
path: /documentation/corenfc/nfcndefreadersession/restartpolling()
url: https://developer.apple.com/documentation/corenfc/nfcndefreadersession/restartpolling()
kind: method
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# restartPolling()

*Instance Method*

Restarts the polling sequence so the reader session can discover new tags.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
func restartPolling()
```

## Discussion

After restarting the polling sequence, the reader session sends newly detected tags to the session’s delegate method [`readerSession(_:didDetect:)`](../nfcndefreadersessiondelegate/readersession(__diddetect_)~b1f3e8.md).

> **Note**
>
>  Tags detected before polling restarts are invalid. Your app should discard any references it has to the invalid tags to free system resources.

Calling [`restartPolling()`](restartpolling().md) has no effect when:

- The session is invalid. If you need to restart the reader session, create a new [`NFCNDEFReaderSession`](../nfcndefreadersession.md).
- The session’s delegate doesn’t implement the [`readerSession(_:didDetect:)`](../nfcndefreadersessiondelegate/readersession(__diddetect_)~b1f3e8.md) method. When this method is missing, the session calls [`readerSession(_:didDetectNDEFs:)`](../nfcndefreadersessiondelegate/readersession(__diddetectndefs_)~018ae4.md) to inform the delegate of new NDEF messages, then restarts the polling sequence.
