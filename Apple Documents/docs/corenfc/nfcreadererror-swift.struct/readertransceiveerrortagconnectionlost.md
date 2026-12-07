---
title: "readerTransceiveErrorTagConnectionLost"
path: /documentation/corenfc/nfcreadererror-swift.struct/readertransceiveerrortagconnectionlost
url: https://developer.apple.com/documentation/corenfc/nfcreadererror-swift.struct/readertransceiveerrortagconnectionlost
kind: property
module: Core NFC
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+"
---

# readerTransceiveErrorTagConnectionLost

*Type Property*

The reader lost the connection to the tag.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+

```swift
static var readerTransceiveErrorTagConnectionLost: NFCReaderError.Code { get }
```

## See Also

### Transceive Errors

- [`readerTransceiveErrorRetryExceeded`](readertransceiveerrorretryexceeded.md) — Too many retries have occurred.
- [`readerTransceiveErrorTagNotConnected`](readertransceiveerrortagnotconnected.md) — The tag isn’t in the connected state.
- [`readerTransceiveErrorTagResponseError`](readertransceiveerrortagresponseerror.md) — The tag has responded with an error.
- [`readerTransceiveErrorSessionInvalidated`](readertransceiveerrorsessioninvalidated.md) — The reader session is invalid.
- [`readerTransceiveErrorPacketTooLong`](readertransceiveerrorpackettoolong.md) — The packet length exceeds the limit supported by the tag.
