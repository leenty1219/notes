---
title: "readerSession(_:didReceive:)"
path: /documentation/corenfc/nfcvasreadersessiondelegate/readersession(_:didreceive:)
url: https://developer.apple.com/documentation/corenfc/nfcvasreadersessiondelegate/readersession(_:didreceive:)
kind: method
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# readerSession(_:didReceive:)

*Instance Method*

Tells the delegate that the reader session received a VAS response.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
func readerSession(_ session: NFCVASReaderSession, didReceive responses: [NFCVASResponse])
```

## Parameters

- `session`: The reader session that calls this method.
- `responses`: An array of [`NFCVASResponse`](../nfcvasresponse.md) objects. The order of the response objects follows the sequence of `GET VAS DATA` sent to the tag by the reader session.

## Discussion

The reader session restarts polling when the detected tag moves from the session’s read range.

## See Also

### Receiving VAS Responses

- [`NFCVASResponse`](../nfcvasresponse.md) — An object representing the response from a single `GET VAS DATA` command.
