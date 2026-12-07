---
title: "download(_:shouldDecodeSourceDataOfMIMEType:)"
path: /documentation/foundation/nsurldownloaddelegate/download(_:shoulddecodesourcedataofmimetype:)
url: https://developer.apple.com/documentation/foundation/nsurldownloaddelegate/download(_:shoulddecodesourcedataofmimetype:)
kind: method
module: Foundation
platforms: "macOS 10.2+"
---

# download(_:shouldDecodeSourceDataOfMIMEType:)

*Instance Method*

Sent when a download object determines that the downloaded file is encoded to inquire whether the file should be automatically decoded.

**Availability:** macOS 10.2+

```swift
optional func download(_ download: NSURLDownload, shouldDecodeSourceDataOfMIMEType encodingType: String) -> Bool
```

## Parameters

- `download`: The URL download object sending the message.
- `encodingType`: The type of encoding used by the downloaded file. The supported encoding formats are MacBinary (`"application/macbinary"`), Binhex (`"application/mac-binhex40"`) and gzip (`"application/gzip"`).

## Return Value

[`true`](../../swift/true.md) to decode the file, [`false`](../../swift/false.md) otherwise.

## Discussion

The delegate may receive this message more than once if the file has been encoded multiple times. This method is not called if the downloaded file is not encoded.

## See Also

### Download Data and Responses

- [`download(_:decideDestinationWithSuggestedFilename:)`](download(__decidedestinationwithsuggestedfilename_)~7d23f9.md) — The delegate receives this message when `download` has determined a suggested filename for the downloaded file.
- [`downloadDidBegin(_:)`](downloaddidbegin(__)~0962e3.md) — Sent immediately after a download object begins a download.
- [`download(_:didCreateDestination:)`](download(__didcreatedestination_)~cc7e00.md) — Sent when the destination file is created.
- [`download(_:didReceive:)`](download(__didreceive_)-817z3~af2c6e.md) — Sent when a download object has received sufficient load data to construct the NSURLResponse object for the download.
- [`download(_:didReceiveDataOfLength:)`](download(__didreceivedataoflength_)~12cf72.md) — Sent as a download object receives data incrementally.
- [`download(_:willResumeWith:fromByte:)`](download(__willresumewith_frombyte_)~5ffd55.md) — Sent when a download object has received a response from the server after attempting to resume a download.
- [`download(_:willSend:redirectResponse:)`](download(__willsend_redirectresponse_)~bceec8.md) — Sent when the download object determines that it must change URLs in order to continue loading a request.
