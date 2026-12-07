---
title: "readerTransceiveErrorPacketTooLong"
path: /documentation/corenfc/nfcreadererror-swift.struct/readertransceiveerrorpackettoolong
url: https://developer.apple.com/documentation/corenfc/nfcreadererror-swift.struct/readertransceiveerrorpackettoolong
kind: property
module: Core NFC
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+"
---

# readerTransceiveErrorPacketTooLong

*Type Property*

The packet length exceeds the limit supported by the tag.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+

```swift
static var readerTransceiveErrorPacketTooLong: NFCReaderError.Code { get }
```

## See Also

### Transceive Errors

- [`readerTransceiveErrorRetryExceeded`](readertransceiveerrorretryexceeded.md) — Too many retries have occurred.
- [`readerTransceiveErrorTagConnectionLost`](readertransceiveerrortagconnectionlost.md) — The reader lost the connection to the tag.
- [`readerTransceiveErrorTagNotConnected`](readertransceiveerrortagnotconnected.md) — The tag isn’t in the connected state.
- [`readerTransceiveErrorTagResponseError`](readertransceiveerrortagresponseerror.md) — The tag has responded with an error.
- [`readerTransceiveErrorSessionInvalidated`](readertransceiveerrorsessioninvalidated.md) — The reader session is invalid.
