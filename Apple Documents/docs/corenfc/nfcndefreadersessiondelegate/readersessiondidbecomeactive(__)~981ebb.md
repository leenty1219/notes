---
title: "readerSessionDidBecomeActive(_:)"
path: /documentation/corenfc/nfcndefreadersessiondelegate/readersessiondidbecomeactive(_:)
url: https://developer.apple.com/documentation/corenfc/nfcndefreadersessiondelegate/readersessiondidbecomeactive(_:)
kind: method
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# readerSessionDidBecomeActive(_:)

*Instance Method*

Tells the delegate that the reader session is active.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
optional func readerSessionDidBecomeActive(_ session: NFCNDEFReaderSession)
```

## Parameters

- `session`: The active reader session. Only one session can be active at a time.

## Discussion

The reader session calls this method after the device begins scanning for new tags.
