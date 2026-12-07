---
title: "ndefReaderSessionErrorTagUpdateFailure"
path: /documentation/corenfc/nfcreadererror-swift.struct/ndefreadersessionerrortagupdatefailure
url: https://developer.apple.com/documentation/corenfc/nfcreadererror-swift.struct/ndefreadersessionerrortagupdatefailure
kind: property
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# ndefReaderSessionErrorTagUpdateFailure

*Type Property*

The reader session failed to update the NDEF tag.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
static var ndefReaderSessionErrorTagUpdateFailure: NFCReaderError.Code { get }
```

## See Also

### NDEF Tag Errors

- [`ndefReaderSessionErrorTagNotWritable`](ndefreadersessionerrortagnotwritable.md) — The NDEF tag isn’t writable.
- [`ndefReaderSessionErrorTagSizeTooSmall`](ndefreadersessionerrortagsizetoosmall.md) — The NDEF tag memory size is too small to store the data.
- [`ndefReaderSessionErrorZeroLengthMessage`](ndefreadersessionerrorzerolengthmessage.md) — The NDEF tag doesn’t contain an NDEF message.
