---
title: "readerSession(_:didInvalidateWithError:)"
path: /documentation/corenfc/nfcvasreadersessiondelegate/readersession(_:didinvalidatewitherror:)
url: https://developer.apple.com/documentation/corenfc/nfcvasreadersessiondelegate/readersession(_:didinvalidatewitherror:)
kind: method
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# readerSession(_:didInvalidateWithError:)

*Instance Method*

Tells the delegate that the session become invalid and provides the reason.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
func readerSession(_ session: NFCVASReaderSession, didInvalidateWithError error: any Error)
```

## Parameters

- `session`: The reader session that calls this method.
- `error`: The error indicating the reason for invalidating the session.

## Discussion

Your app should release any references it has to the reader session that called this method.
