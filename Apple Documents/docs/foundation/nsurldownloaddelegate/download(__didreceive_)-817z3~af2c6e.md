---
title: "download(_:didReceive:)"
path: /documentation/foundation/nsurldownloaddelegate/download(_:didreceive:)-817z3
url: https://developer.apple.com/documentation/foundation/nsurldownloaddelegate/download(_:didreceive:)-817z3
kind: method
module: Foundation
platforms: "macOS 10.2+"
---

# download(_:didReceive:)

*Instance Method*

Sent when a download object has received sufficient load data to construct the NSURLResponse object for the download.

**Availability:** macOS 10.2+

```swift
optional func download(_ download: NSURLDownload, didReceive response: URLResponse)
```

## Parameters

- `download`: The URL download object sending the message.
- `response`: The URL response object received as part of the download. `response` is immutable and will not be modified after this method is called.

## Discussion

In some rare cases, multiple responses may be received for a single download. In this case, the client should assume that each new response resets the download progress to 0 and should check the new response for the expected content length.

## See Also

### Download Data and Responses

- [`download(_:decideDestinationWithSuggestedFilename:)`](download(__decidedestinationwithsuggestedfilename_)~7d23f9.md) — The delegate receives this message when `download` has determined a suggested filename for the downloaded file.
- [`downloadDidBegin(_:)`](downloaddidbegin(__)~0962e3.md) — Sent immediately after a download object begins a download.
- [`download(_:didCreateDestination:)`](download(__didcreatedestination_)~cc7e00.md) — Sent when the destination file is created.
- [`download(_:didReceiveDataOfLength:)`](download(__didreceivedataoflength_)~12cf72.md) — Sent as a download object receives data incrementally.
- [`download(_:shouldDecodeSourceDataOfMIMEType:)`](download(__shoulddecodesourcedataofmimetype_)~6ae6b9.md) — Sent when a download object determines that the downloaded file is encoded to inquire whether the file should be automatically decoded.
- [`download(_:willResumeWith:fromByte:)`](download(__willresumewith_frombyte_)~5ffd55.md) — Sent when a download object has received a response from the server after attempting to resume a download.
- [`download(_:willSend:redirectResponse:)`](download(__willsend_redirectresponse_)~bceec8.md) — Sent when the download object determines that it must change URLs in order to continue loading a request.
