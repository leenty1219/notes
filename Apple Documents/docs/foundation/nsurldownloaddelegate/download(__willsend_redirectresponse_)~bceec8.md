---
title: "download(_:willSend:redirectResponse:)"
path: /documentation/foundation/nsurldownloaddelegate/download(_:willsend:redirectresponse:)
url: https://developer.apple.com/documentation/foundation/nsurldownloaddelegate/download(_:willsend:redirectresponse:)
kind: method
module: Foundation
platforms: "macOS 10.2+"
---

# download(_:willSend:redirectResponse:)

*Instance Method*

Sent when the download object determines that it must change URLs in order to continue loading a request.

**Availability:** macOS 10.2+

```swift
optional func download(_ download: NSURLDownload, willSend request: URLRequest, redirectResponse: URLResponse?) -> URLRequest?
```

## Parameters

- `download`: The URL download object sending the message.
- `request`: The proposed redirected request. The delegate should inspect the redirected request to verify that it meets its needs, and create a copy with new attributes to return to the connection if necessary.
- `redirectResponse`: The URL response that caused the redirect. May be `nil` in cases where this method is not being sent as a result of involving the delegate in redirect processing.

## Return Value

The actual URL request to use in light of the redirection response. The delegate may copy and modify `request` as necessary to change its attributes, return `request` unmodified, or return `nil`.

## Discussion

If the delegate wishes to cancel the redirect, it should call the `download` object’s [`cancel()`](../nsurldownload/cancel().md) method. Alternatively, the delegate method can return `nil` to cancel the redirect, and the download will continue to process. This has special relevance in the case where `redirectResponse` is not `nil`. In this case, any data that is loaded for the download will be sent to the delegate, and the delegate will receive a [`downloadDidFinish(_:)`](downloaddidfinish(__)~e6071e.md) or [`download(_:didFailWithError:)`](download(__didfailwitherror_)~116a0e.md) message, as appropriate.

### Special Considerations

The delegate can receive this message as a result of transforming a request’s URL to its canonical form, or for protocol-specific reasons, such as an HTTP redirect. The delegate implementation should be prepared to receive this message multiple times.

## See Also

### Download Data and Responses

- [`download(_:decideDestinationWithSuggestedFilename:)`](download(__decidedestinationwithsuggestedfilename_)~7d23f9.md) — The delegate receives this message when `download` has determined a suggested filename for the downloaded file.
- [`downloadDidBegin(_:)`](downloaddidbegin(__)~0962e3.md) — Sent immediately after a download object begins a download.
- [`download(_:didCreateDestination:)`](download(__didcreatedestination_)~cc7e00.md) — Sent when the destination file is created.
- [`download(_:didReceive:)`](download(__didreceive_)-817z3~af2c6e.md) — Sent when a download object has received sufficient load data to construct the NSURLResponse object for the download.
- [`download(_:didReceiveDataOfLength:)`](download(__didreceivedataoflength_)~12cf72.md) — Sent as a download object receives data incrementally.
- [`download(_:shouldDecodeSourceDataOfMIMEType:)`](download(__shoulddecodesourcedataofmimetype_)~6ae6b9.md) — Sent when a download object determines that the downloaded file is encoded to inquire whether the file should be automatically decoded.
- [`download(_:willResumeWith:fromByte:)`](download(__willresumewith_frombyte_)~5ffd55.md) — Sent when a download object has received a response from the server after attempting to resume a download.
