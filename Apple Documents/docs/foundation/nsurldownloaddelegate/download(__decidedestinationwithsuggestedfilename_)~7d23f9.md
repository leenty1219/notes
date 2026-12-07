---
title: "download(_:decideDestinationWithSuggestedFilename:)"
path: /documentation/foundation/nsurldownloaddelegate/download(_:decidedestinationwithsuggestedfilename:)
url: https://developer.apple.com/documentation/foundation/nsurldownloaddelegate/download(_:decidedestinationwithsuggestedfilename:)
kind: method
module: Foundation
platforms: "macOS 10.2+"
---

# download(_:decideDestinationWithSuggestedFilename:)

*Instance Method*

The delegate receives this message when `download` has determined a suggested filename for the downloaded file.

**Availability:** macOS 10.2+

```swift
optional func download(_ download: NSURLDownload, decideDestinationWithSuggestedFilename filename: String)
```

## Parameters

- `download`: The URL download object sending the message.
- `filename`: The suggested filename for the download.

## Discussion

The suggested filename is either derived from the last path component of the URL and the MIME type or, if the download was encoded, from the encoding. If the delegate wishes to modify the path, it should send [`setDestination(_:allowOverwrite:)`](../nsurldownload/setdestination(__allowoverwrite_)~d80b6b.md) to `download`.

### Special Considerations

The delegate will not receive this message if `setDestination:allowOverwrite:` has already been called for the download.

## See Also

### Download Data and Responses

- [`downloadDidBegin(_:)`](downloaddidbegin(__)~0962e3.md) — Sent immediately after a download object begins a download.
- [`download(_:didCreateDestination:)`](download(__didcreatedestination_)~cc7e00.md) — Sent when the destination file is created.
- [`download(_:didReceive:)`](download(__didreceive_)-817z3~af2c6e.md) — Sent when a download object has received sufficient load data to construct the NSURLResponse object for the download.
- [`download(_:didReceiveDataOfLength:)`](download(__didreceivedataoflength_)~12cf72.md) — Sent as a download object receives data incrementally.
- [`download(_:shouldDecodeSourceDataOfMIMEType:)`](download(__shoulddecodesourcedataofmimetype_)~6ae6b9.md) — Sent when a download object determines that the downloaded file is encoded to inquire whether the file should be automatically decoded.
- [`download(_:willResumeWith:fromByte:)`](download(__willresumewith_frombyte_)~5ffd55.md) — Sent when a download object has received a response from the server after attempting to resume a download.
- [`download(_:willSend:redirectResponse:)`](download(__willsend_redirectresponse_)~bceec8.md) — Sent when the download object determines that it must change URLs in order to continue loading a request.
