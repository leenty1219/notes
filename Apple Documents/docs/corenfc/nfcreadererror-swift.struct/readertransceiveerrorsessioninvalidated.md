---
title: "readerTransceiveErrorSessionInvalidated"
path: /documentation/corenfc/nfcreadererror-swift.struct/readertransceiveerrorsessioninvalidated
url: https://developer.apple.com/documentation/corenfc/nfcreadererror-swift.struct/readertransceiveerrorsessioninvalidated
kind: property
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# readerTransceiveErrorSessionInvalidated

*Type Property*

The reader session is invalid.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
static var readerTransceiveErrorSessionInvalidated: NFCReaderError.Code { get }
```

## See Also

### Transceive Errors

- [`readerTransceiveErrorRetryExceeded`](readertransceiveerrorretryexceeded.md) — Too many retries have occurred.
- [`readerTransceiveErrorTagConnectionLost`](readertransceiveerrortagconnectionlost.md) — The reader lost the connection to the tag.
- [`readerTransceiveErrorTagNotConnected`](readertransceiveerrortagnotconnected.md) — The tag isn’t in the connected state.
- [`readerTransceiveErrorTagResponseError`](readertransceiveerrortagresponseerror.md) — The tag has responded with an error.
- [`readerTransceiveErrorPacketTooLong`](readertransceiveerrorpackettoolong.md) — The packet length exceeds the limit supported by the tag.
