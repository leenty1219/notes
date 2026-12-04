---
title: "readerSession(_:didInvalidateWithError:)"
path: /documentation/corenfc/nfcndefreadersessiondelegate/readersession(_:didinvalidatewitherror:)
url: https://developer.apple.com/documentation/corenfc/nfcndefreadersessiondelegate/readersession(_:didinvalidatewitherror:)
kind: method
module: Core NFC
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+"
---

# readerSession(_:didInvalidateWithError:)

*Instance Method*

Tells the delegate the reason for invalidating a reader session.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+

```swift
func readerSession(_ session: NFCNDEFReaderSession, didInvalidateWithError error: any Error)
```

## Parameters

- `session`: The session that has become invalid. Your app should discard any references it has to this session.
- `error`: The error indicating the reason for invalidation of the session.
