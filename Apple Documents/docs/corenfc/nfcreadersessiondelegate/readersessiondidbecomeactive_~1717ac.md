---
title: "readerSessionDidBecomeActive:"
path: /documentation/corenfc/nfcreadersessiondelegate/readersessiondidbecomeactive:
url: https://developer.apple.com/documentation/corenfc/nfcreadersessiondelegate/readersessiondidbecomeactive:
kind: method
module: Core NFC
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+"
---

# readerSessionDidBecomeActive:

*Instance Method*

Tells you when radio-frequency polling is enabled and the reader session has become active and is scanning for tags.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+

```occ
- (void) readerSessionDidBecomeActive:(NFCReaderSession *) session;
```

## Parameters

- `session`: The reader session that is active.

## See Also

### Getting the Status of a Reader Session

- [`readerSession:didDetectTags:`](readersession_diddetecttags_~2c1dff.md) — Provides an array of tags detected by the reader session.
- [`readerSession:didInvalidateWithError:`](readersession_didinvalidatewitherror_~5a1007.md) — Provides information about the error that invalidated the reader session.
