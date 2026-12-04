---
title: "readerSession:didInvalidateWithError:"
path: /documentation/corenfc/nfcreadersessiondelegate/readersession:didinvalidatewitherror:
url: https://developer.apple.com/documentation/corenfc/nfcreadersessiondelegate/readersession:didinvalidatewitherror:
kind: method
module: Core NFC
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+"
---

# readerSession:didInvalidateWithError:

*Instance Method*

Provides information about the error that invalidated the reader session.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+

```occ
- (void) readerSession:(NFCReaderSession *) session didInvalidateWithError:(NSError *) error;
```

## Parameters

- `session`: The reader session that is invalid.
- `error`: A value that indicates the reason for invalidation.

## Discussion

This method is called when the reader session becomes invalid, at which time the client should discard the returned reader session object.

## See Also

### Getting the Status of a Reader Session

- [`readerSession:didDetectTags:`](readersession_diddetecttags_~2c1dff.md) — Provides an array of tags detected by the reader session.
- [`readerSessionDidBecomeActive:`](readersessiondidbecomeactive_~1717ac.md) — Tells you when radio-frequency polling is enabled and the reader session has become active and is scanning for tags.
