---
title: "download(resumeFrom:delegate:)"
path: /documentation/foundation/urlsession/download(resumefrom:delegate:)
url: https://developer.apple.com/documentation/foundation/urlsession/download(resumefrom:delegate:)
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# download(resumeFrom:delegate:)

*Instance Method*

Resumes a previously-paused download and delivers the URL of the saved file asynchronously.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
func download(resumeFrom resumeData: Data, delegate: (any URLSessionTaskDelegate)? = nil) async throws -> (URL, URLResponse)
```

## Parameters

- `resumeData`: A data object that provides the data necessary to resume a download.
- `delegate`: A delegate that receives life cycle and authentication challenge callbacks as the transfer progresses.

## Return Value

An asynchronously-delivered tuple that contains the location of the downloaded file as a URL, and a [`URLResponse`](../urlresponse.md).

## Discussion

Your app can obtain a `resumeData` object in two ways:

- If your app cancels an existing transfer by calling [`cancel(byProducingResumeData:)`](../urlsessiondownloadtask/cancel(byproducingresumedata_)~3b2466.md), the session object passes a `resumeData` object to the completion handler that you provided in that call.
- If a transfer fails, the session object provides an `NSError` object either to its delegate or to the task’s completion handler. In that object, the [`NSURLSessionDownloadTaskResumeData`](../nsurlsessiondownloadtaskresumedata.md) key in the `userInfo` dictionary contains a `resumeData` object.

## See Also

### Performing asynchronous transfers

- [`bytes(for:delegate:)`](bytes(for_delegate_)~539ea9.md) — Retrieves the contents of a URL based on the specified URL request and delivers an asynchronous sequence of bytes.
- [`bytes(from:delegate:)`](bytes(from_delegate_)~3de4aa.md) — Retrieves the contents of a given URL and delivers an asynchronous sequence of bytes.
- [`URLSession.AsyncBytes`](asyncbytes.md) — An asynchronous sequence of bytes.
- [`data(for:delegate:)`](data(for_delegate_)~5688fa.md) — Downloads the contents of a URL based on the specified URL request and delivers the data asynchronously.
- [`data(from:delegate:)`](data(from_delegate_)~6bd07f.md) — Retrieves the contents of a URL and delivers the data asynchronously.
- [`data(for:)`](data(for_)~65c77f.md) — Convenience method to load data using a URLRequest, creates and resumes a URLSessionDataTask internally.
- [`data(from:)`](data(from_)~3145bb.md) — Convenience method to load data using a URL, creates and resumes a URLSessionDataTask internally.
- [`download(for:delegate:)`](download(for_delegate_)~d34161.md) — Retrieves the contents of a URL based on the specified URL request and delivers the URL of the saved file asynchronously.
- [`download(from:delegate:)`](download(from_delegate_)~131026.md) — Retrieves the contents of a URL and delivers the URL of the saved file asynchronously.
- [`upload(for:from:delegate:)`](upload(for_from_delegate_)~813252.md) — Uploads data to a URL based on the specified URL request and delivers the result asynchronously.
- [`upload(for:fromFile:delegate:)`](upload(for_fromfile_delegate_)~5734fb.md) — Uploads data to a URL and delivers the result asynchronously.
- [`upload(for:from:)`](upload(for_from_)~52a2a1.md) — Convenience method to upload data using a URLRequest, creates and resumes a URLSessionUploadTask internally.
- [`upload(for:fromFile:)`](upload(for_fromfile_)~73f96f.md) — Convenience method to upload data using a URLRequest, creates and resumes a URLSessionUploadTask internally.
- [`URLSessionTaskDelegate`](../urlsessiontaskdelegate.md) — A protocol that defines methods that URL session instances call on their delegates to handle task-level events.
