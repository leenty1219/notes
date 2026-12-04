---
title: "tagReaderSessionDidBecomeActive(_:)"
path: /documentation/corenfc/nfctagreadersessiondelegate-2joku/tagreadersessiondidbecomeactive(_:)
url: https://developer.apple.com/documentation/corenfc/nfctagreadersessiondelegate-2joku/tagreadersessiondidbecomeactive(_:)
kind: method
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+"
---

# tagReaderSessionDidBecomeActive(_:)

*Instance Method*

Tells the delegate that the reader session is active.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+

```swift
func tagReaderSessionDidBecomeActive(_ session: NFCTagReaderSession)
```

## Parameters

- `session`: The active reader session. Only one session can be active at a time.

## Discussion

The reader session calls this method after the device begins scanning for new tags.
