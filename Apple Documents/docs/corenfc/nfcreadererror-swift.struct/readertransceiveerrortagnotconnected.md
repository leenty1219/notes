---
title: "readerTransceiveErrorTagNotConnected"
path: /documentation/corenfc/nfcreadererror-swift.struct/readertransceiveerrortagnotconnected
url: https://developer.apple.com/documentation/corenfc/nfcreadererror-swift.struct/readertransceiveerrortagnotconnected
kind: property
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# readerTransceiveErrorTagNotConnected

*Type Property*

The tag isn’t in the connected state.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
static var readerTransceiveErrorTagNotConnected: NFCReaderError.Code { get }
```

## See Also

### Transceive Errors

- [`readerTransceiveErrorRetryExceeded`](readertransceiveerrorretryexceeded.md) — Too many retries have occurred.
- [`readerTransceiveErrorTagConnectionLost`](readertransceiveerrortagconnectionlost.md) — The reader lost the connection to the tag.
- [`readerTransceiveErrorTagResponseError`](readertransceiveerrortagresponseerror.md) — The tag has responded with an error.
- [`readerTransceiveErrorSessionInvalidated`](readertransceiveerrorsessioninvalidated.md) — The reader session is invalid.
- [`readerTransceiveErrorPacketTooLong`](readertransceiveerrorpackettoolong.md) — The packet length exceeds the limit supported by the tag.
