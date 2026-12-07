---
title: "readerTransceiveErrorRetryExceeded"
path: /documentation/corenfc/nfcreadererror-swift.struct/readertransceiveerrorretryexceeded
url: https://developer.apple.com/documentation/corenfc/nfcreadererror-swift.struct/readertransceiveerrorretryexceeded
kind: property
module: Core NFC
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+"
---

# readerTransceiveErrorRetryExceeded

*Type Property*

Too many retries have occurred.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+

```swift
static var readerTransceiveErrorRetryExceeded: NFCReaderError.Code { get }
```

## See Also

### Transceive Errors

- [`readerTransceiveErrorTagConnectionLost`](readertransceiveerrortagconnectionlost.md) — The reader lost the connection to the tag.
- [`readerTransceiveErrorTagNotConnected`](readertransceiveerrortagnotconnected.md) — The tag isn’t in the connected state.
- [`readerTransceiveErrorTagResponseError`](readertransceiveerrortagresponseerror.md) — The tag has responded with an error.
- [`readerTransceiveErrorSessionInvalidated`](readertransceiveerrorsessioninvalidated.md) — The reader session is invalid.
- [`readerTransceiveErrorPacketTooLong`](readertransceiveerrorpackettoolong.md) — The packet length exceeds the limit supported by the tag.
