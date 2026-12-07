---
title: "tagReaderSessionDidBecomeActive:"
path: /documentation/corenfc/nfctagreadersessiondelegate-5gxiw/tagreadersessiondidbecomeactive:
url: https://developer.apple.com/documentation/corenfc/nfctagreadersessiondelegate-5gxiw/tagreadersessiondidbecomeactive:
kind: method
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# tagReaderSessionDidBecomeActive:

*Instance Method*

Tells the delegate that the reader session is active.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```occ
- (void) tagReaderSessionDidBecomeActive:(NFCTagReaderSession *) session;
```

## Parameters

- `session`: The active reader session. Only one session can be active at a time.

## Discussion

The reader session calls this method after the device begins scanning for new tags.
