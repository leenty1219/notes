---
title: "readerSessionInvalidationErrorUserCanceled"
path: /documentation/corenfc/nfcreadererror-swift.struct/readersessioninvalidationerrorusercanceled
url: https://developer.apple.com/documentation/corenfc/nfcreadererror-swift.struct/readersessioninvalidationerrorusercanceled
kind: property
module: Core NFC
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+"
---

# readerSessionInvalidationErrorUserCanceled

*Type Property*

The user canceled the reader session.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+

```swift
static var readerSessionInvalidationErrorUserCanceled: NFCReaderError.Code { get }
```

## See Also

### Session Errors

- [`readerSessionInvalidationErrorFirstNDEFTagRead`](readersessioninvalidationerrorfirstndeftagread.md) — The first NDEF tag read by this session is invalid.
- [`readerSessionInvalidationErrorSessionTerminatedUnexpectedly`](readersessioninvalidationerrorsessionterminatedunexpectedly.md) — The reader session terminated unexpectedly.
- [`readerSessionInvalidationErrorSessionTimeout`](readersessioninvalidationerrorsessiontimeout.md) — The reader session timed out.
- [`readerSessionInvalidationErrorSystemIsBusy`](readersessioninvalidationerrorsystemisbusy.md) — The reader session failed because the system is busy.
