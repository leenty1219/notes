---
title: "NSURLDownloadDelegate"
path: /documentation/foundation/nsurldownloaddelegate
url: https://developer.apple.com/documentation/foundation/nsurldownloaddelegate
kind: protocol
module: Foundation
platforms: "macOS 10.2+"
---

# NSURLDownloadDelegate

*Protocol*

A protocol that URL download delegates implement to interact with a URL download request.

**Availability:** macOS 10.2+

```swift
protocol NSURLDownloadDelegate : NSObjectProtocol
```

## Overview

The [`NSURLDownloadDelegate`](nsurldownloaddelegate.md) protocol defines methods that allow an object to receive informational callbacks about the asynchronous load of a download’s URL request. Other delegate methods provide facilities that allow the delegate to customize the process of performing an asynchronous URL load.

Note that these delegate methods will be called on the thread that started the asynchronous load operation for the associated [`NSURLDownload`](nsurldownload.md) object.

- A [`downloadDidBegin(_:)`](nsurldownloaddelegate/downloaddidbegin(__)~0962e3.md) message will be sent to the delegate immediately upon starting the download.
- Zero or more [`download(_:willSend:redirectResponse:)`](nsurldownloaddelegate/download(__willsend_redirectresponse_)~bceec8.md) messages will be sent to the delegate before any further messages are sent if it is determined that the download must redirect to a new location. The delegate can allow the redirect, modify the destination or deny the redirect.
- Zero or more [`download(_:didReceive:)`](nsurldownloaddelegate/download(__didreceive_)-1pc0v~862600.md) messages will be sent to the delegate if it is necessary to authenticate in order to download the request and NSURLDownload does not already have authenticated credentials.
- Zero or more [`download(_:didCancel:)`](nsurldownloaddelegate/download(__didcancel_)~069c27.md) messages will be sent to the delegate if [`NSURLDownload`](nsurldownload.md) cancels the authentication challenge due to encountering a protocol implementation error.
- Zero or more [`download(_:didReceive:)`](nsurldownloaddelegate/download(__didreceive_)-817z3~af2c6e.md) messages will be sent to the delegate before receiving a [`download(_:didReceiveDataOfLength:)`](nsurldownloaddelegate/download(__didreceivedataoflength_)~12cf72.md) message. The only case where [`download(_:didReceive:)`](nsurldownloaddelegate/download(__didreceive_)-817z3~af2c6e.md) is not sent to a delegate is when the protocol implementation encounters an error before a response could be created.
- Zero or more [`download(_:didReceiveDataOfLength:)`](nsurldownloaddelegate/download(__didreceivedataoflength_)~12cf72.md) messages will be sent before [`downloadDidFinish(_:)`](nsurldownloaddelegate/downloaddidfinish(__)~e6071e.md) or [`download(_:didFailWithError:)`](nsurldownloaddelegate/download(__didfailwitherror_)~116a0e.md) is sent to the delegate.
- Zero or one [`download(_:decideDestinationWithSuggestedFilename:)`](nsurldownloaddelegate/download(__decidedestinationwithsuggestedfilename_)~7d23f9.md) will be sent to the delegate when sufficient information has been received to determine the suggested filename for the downloaded file. The delegate will not receive this message if [`setDestination(_:allowOverwrite:)`](nsurldownload/setdestination(__allowoverwrite_)~d80b6b.md) has already been sent to the [`NSURLDownload`](nsurldownload.md) instance.
- A [`download(_:didCreateDestination:)`](nsurldownloaddelegate/download(__didcreatedestination_)~cc7e00.md) message will be sent to the delegate when the [`NSURLDownload`](nsurldownload.md) instance creates the file on disk.
- If NSURLDownload determines that the downloaded file is in a format that it is able to decode (MacBinary, Binhex or gzip), the delegate will receive a [`download(_:shouldDecodeSourceDataOfMIMEType:)`](nsurldownloaddelegate/download(__shoulddecodesourcedataofmimetype_)~6ae6b9.md). The delegate should return [`true`](../swift/true.md) to decode the data, [`false`](../swift/false.md) otherwise.
- Unless an [`NSURLDownload`](nsurldownload.md) instance receives a [`cancel()`](nsurldownload/cancel().md) message, the delegate will receive one and only one [`downloadDidFinish(_:)`](nsurldownloaddelegate/downloaddidfinish(__)~e6071e.md) or [`download(_:didFailWithError:)`](nsurldownloaddelegate/download(__didfailwitherror_)~116a0e.md) message, but never both. In addition, once either of these messages are sent, the delegate will receive no further messages for the given [`NSURLDownload`](nsurldownload.md).

## Topics

### Download Authentication

- [`download(_:canAuthenticateAgainstProtectionSpace:)`](nsurldownloaddelegate/download(__canauthenticateagainstprotectionspace_)~7ad9c1.md) — Sent to determine whether the delegate is able to respond to a protection space’s form of authentication.
- [`download(_:didCancel:)`](nsurldownloaddelegate/download(__didcancel_)~069c27.md) — Sent if an authentication challenge is canceled due to the protocol implementation encountering an error.
- [`download(_:didReceive:)`](nsurldownloaddelegate/download(__didreceive_)-1pc0v~862600.md) — Sent when the URL download must authenticate a challenge in order to download the request.
- [`downloadShouldUseCredentialStorage(_:)`](nsurldownloaddelegate/downloadshouldusecredentialstorage(__)~13d5d7.md) — Sent to determine whether the URL loader should consult the credential storage to authenticate the download.

### Download Data and Responses

- [`download(_:decideDestinationWithSuggestedFilename:)`](nsurldownloaddelegate/download(__decidedestinationwithsuggestedfilename_)~7d23f9.md) — The delegate receives this message when `download` has determined a suggested filename for the downloaded file.
- [`downloadDidBegin(_:)`](nsurldownloaddelegate/downloaddidbegin(__)~0962e3.md) — Sent immediately after a download object begins a download.
- [`download(_:didCreateDestination:)`](nsurldownloaddelegate/download(__didcreatedestination_)~cc7e00.md) — Sent when the destination file is created.
- [`download(_:didReceive:)`](nsurldownloaddelegate/download(__didreceive_)-817z3~af2c6e.md) — Sent when a download object has received sufficient load data to construct the NSURLResponse object for the download.
- [`download(_:didReceiveDataOfLength:)`](nsurldownloaddelegate/download(__didreceivedataoflength_)~12cf72.md) — Sent as a download object receives data incrementally.
- [`download(_:shouldDecodeSourceDataOfMIMEType:)`](nsurldownloaddelegate/download(__shoulddecodesourcedataofmimetype_)~6ae6b9.md) — Sent when a download object determines that the downloaded file is encoded to inquire whether the file should be automatically decoded.
- [`download(_:willResumeWith:fromByte:)`](nsurldownloaddelegate/download(__willresumewith_frombyte_)~5ffd55.md) — Sent when a download object has received a response from the server after attempting to resume a download.
- [`download(_:willSend:redirectResponse:)`](nsurldownloaddelegate/download(__willsend_redirectresponse_)~bceec8.md) — Sent when the download object determines that it must change URLs in order to continue loading a request.

### Download Completion

- [`download(_:didFailWithError:)`](nsurldownloaddelegate/download(__didfailwitherror_)~116a0e.md) — Sent if the download fails or if an I/O error occurs when the file is written to disk.
- [`downloadDidFinish(_:)`](nsurldownloaddelegate/downloaddidfinish(__)~e6071e.md) — Sent when a download object has completed downloading successfully and has written its results to disk.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### URL Download

- [`NSURLDownload`](nsurldownload.md) — An object that downloads a resource asynchronously and saves the data to a file.
