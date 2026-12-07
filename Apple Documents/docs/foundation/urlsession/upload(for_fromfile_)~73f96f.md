---
title: "upload(for:fromFile:)"
path: /documentation/foundation/urlsession/upload(for:fromfile:)
url: https://developer.apple.com/documentation/foundation/urlsession/upload(for:fromfile:)
kind: method
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# upload(for:fromFile:)

*Instance Method*

Convenience method to upload data using a URLRequest, creates and resumes a URLSessionUploadTask internally.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func upload(for request: URLRequest, fromFile fileURL: URL) async throws -> (Data, URLResponse)
```

## Parameters

- `request`: The URLRequest for which to upload data.
- `fileURL`: File to upload.

## Return Value

Data and response.

## Mentioned in

- [Pausing and resuming uploads](../pausing-and-resuming-uploads.md)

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
- [`download(resumeFrom:delegate:)`](download(resumefrom_delegate_)~984cc8.md) — Resumes a previously-paused download and delivers the URL of the saved file asynchronously.
- [`upload(for:from:delegate:)`](upload(for_from_delegate_)~813252.md) — Uploads data to a URL based on the specified URL request and delivers the result asynchronously.
- [`upload(for:fromFile:delegate:)`](upload(for_fromfile_delegate_)~5734fb.md) — Uploads data to a URL and delivers the result asynchronously.
- [`upload(for:from:)`](upload(for_from_)~52a2a1.md) — Convenience method to upload data using a URLRequest, creates and resumes a URLSessionUploadTask internally.
- [`URLSessionTaskDelegate`](../urlsessiontaskdelegate.md) — A protocol that defines methods that URL session instances call on their delegates to handle task-level events.
