---
title: "ndefReaderSessionErrorTagSizeTooSmall"
path: /documentation/corenfc/nfcreadererror-swift.struct/ndefreadersessionerrortagsizetoosmall
url: https://developer.apple.com/documentation/corenfc/nfcreadererror-swift.struct/ndefreadersessionerrortagsizetoosmall
kind: property
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# ndefReaderSessionErrorTagSizeTooSmall

*Type Property*

The NDEF tag memory size is too small to store the data.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
static var ndefReaderSessionErrorTagSizeTooSmall: NFCReaderError.Code { get }
```

## See Also

### NDEF Tag Errors

- [`ndefReaderSessionErrorTagNotWritable`](ndefreadersessionerrortagnotwritable.md) — The NDEF tag isn’t writable.
- [`ndefReaderSessionErrorTagUpdateFailure`](ndefreadersessionerrortagupdatefailure.md) — The reader session failed to update the NDEF tag.
- [`ndefReaderSessionErrorZeroLengthMessage`](ndefreadersessionerrorzerolengthmessage.md) — The NDEF tag doesn’t contain an NDEF message.
