---
title: "ndefReaderSessionErrorTagNotWritable"
path: /documentation/corenfc/nfcreadererror-swift.struct/ndefreadersessionerrortagnotwritable
url: https://developer.apple.com/documentation/corenfc/nfcreadererror-swift.struct/ndefreadersessionerrortagnotwritable
kind: property
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# ndefReaderSessionErrorTagNotWritable

*Type Property*

The NDEF tag isn’t writable.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
static var ndefReaderSessionErrorTagNotWritable: NFCReaderError.Code { get }
```

## See Also

### NDEF Tag Errors

- [`ndefReaderSessionErrorTagSizeTooSmall`](ndefreadersessionerrortagsizetoosmall.md) — The NDEF tag memory size is too small to store the data.
- [`ndefReaderSessionErrorTagUpdateFailure`](ndefreadersessionerrortagupdatefailure.md) — The reader session failed to update the NDEF tag.
- [`ndefReaderSessionErrorZeroLengthMessage`](ndefreadersessionerrorzerolengthmessage.md) — The NDEF tag doesn’t contain an NDEF message.
