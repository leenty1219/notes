---
title: "readerSession:didDetectTags:"
path: /documentation/corenfc/nfcreadersessiondelegate/readersession:diddetecttags:
url: https://developer.apple.com/documentation/corenfc/nfcreadersessiondelegate/readersession:diddetecttags:
kind: method
module: Core NFC
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+"
---

# readerSession:didDetectTags:

*Instance Method*

Provides an array of tags detected by the reader session.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+

```occ
- (void) readerSession:(NFCReaderSession *) session didDetectTags:(NSArray<__kindof id<NFCTag>> *) tags;
```

## Parameters

- `session`: The reader session detecting tags.
- `tags`: An array of [`NFCTag`](../nfctag-swift.enum.md) objects that were detected.

## Discussion

This method is called when the reader session detects NFC tags in a polling sequence.

## See Also

### Getting the Status of a Reader Session

- [`readerSession:didInvalidateWithError:`](readersession_didinvalidatewitherror_~5a1007.md) — Provides information about the error that invalidated the reader session.
- [`readerSessionDidBecomeActive:`](readersessiondidbecomeactive_~1717ac.md) — Tells you when radio-frequency polling is enabled and the reader session has become active and is scanning for tags.
