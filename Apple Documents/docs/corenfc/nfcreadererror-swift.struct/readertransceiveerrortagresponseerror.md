---
title: "readerTransceiveErrorTagResponseError"
path: /documentation/corenfc/nfcreadererror-swift.struct/readertransceiveerrortagresponseerror
url: https://developer.apple.com/documentation/corenfc/nfcreadererror-swift.struct/readertransceiveerrortagresponseerror
kind: property
module: Core NFC
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+"
---

# readerTransceiveErrorTagResponseError

*Type Property*

The tag has responded with an error.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+

```swift
static var readerTransceiveErrorTagResponseError: NFCReaderError.Code { get }
```

## See Also

### Transceive Errors

- [`readerTransceiveErrorRetryExceeded`](readertransceiveerrorretryexceeded.md) — Too many retries have occurred.
- [`readerTransceiveErrorTagConnectionLost`](readertransceiveerrortagconnectionlost.md) — The reader lost the connection to the tag.
- [`readerTransceiveErrorTagNotConnected`](readertransceiveerrortagnotconnected.md) — The tag isn’t in the connected state.
- [`readerTransceiveErrorSessionInvalidated`](readertransceiveerrorsessioninvalidated.md) — The reader session is invalid.
- [`readerTransceiveErrorPacketTooLong`](readertransceiveerrorpackettoolong.md) — The packet length exceeds the limit supported by the tag.
