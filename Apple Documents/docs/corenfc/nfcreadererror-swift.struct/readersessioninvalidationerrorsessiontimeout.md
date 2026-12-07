---
title: "readerSessionInvalidationErrorSessionTimeout"
path: /documentation/corenfc/nfcreadererror-swift.struct/readersessioninvalidationerrorsessiontimeout
url: https://developer.apple.com/documentation/corenfc/nfcreadererror-swift.struct/readersessioninvalidationerrorsessiontimeout
kind: property
module: Core NFC
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+"
---

# readerSessionInvalidationErrorSessionTimeout

*Type Property*

The reader session timed out.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+

```swift
static var readerSessionInvalidationErrorSessionTimeout: NFCReaderError.Code { get }
```

## See Also

### Session Errors

- [`readerSessionInvalidationErrorFirstNDEFTagRead`](readersessioninvalidationerrorfirstndeftagread.md) — The first NDEF tag read by this session is invalid.
- [`readerSessionInvalidationErrorSessionTerminatedUnexpectedly`](readersessioninvalidationerrorsessionterminatedunexpectedly.md) — The reader session terminated unexpectedly.
- [`readerSessionInvalidationErrorSystemIsBusy`](readersessioninvalidationerrorsystemisbusy.md) — The reader session failed because the system is busy.
- [`readerSessionInvalidationErrorUserCanceled`](readersessioninvalidationerrorusercanceled.md) — The user canceled the reader session.
