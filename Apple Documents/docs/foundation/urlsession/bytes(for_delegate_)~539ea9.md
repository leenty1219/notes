---
title: "bytes(for:delegate:)"
path: /documentation/foundation/urlsession/bytes(for:delegate:)
url: https://developer.apple.com/documentation/foundation/urlsession/bytes(for:delegate:)
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# bytes(for:delegate:)

*Instance Method*

Retrieves the contents of a URL based on the specified URL request and delivers an asynchronous sequence of bytes.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
func bytes(for request: URLRequest, delegate: (any URLSessionTaskDelegate)? = nil) async throws -> (URLSession.AsyncBytes, URLResponse)
```

## Parameters

- `request`: A URL request object that provides request-specific information such as the URL, cache policy, request type, and body data or body stream.
- `delegate`: A delegate that receives life cycle and authentication challenge callbacks as the transfer progresses.

## Return Value

An asynchronously-delivered tuple that contains a [`URLSession.AsyncBytes`](asyncbytes.md) sequence to iterate over, and a [`URLResponse`](../urlresponse.md).

## Discussion

Use this method when you want to process the bytes while the transfer is underway. You can use a `for`-`await`-`in` loop to handle each byte. For textual data, use the [`URLSession.AsyncBytes`](asyncbytes.md) properties [`characters`](../../swift/asyncsequence/characters.md), [`unicodeScalars`](../../swift/asyncsequence/unicodescalars.md), or [`lines`](../../swift/asyncsequence/lines.md) to receive the content as asynchronous sequences of those types.

To wait until the session finishes transferring data and receive it in a single [`Data`](../data.md) instance, use [`data(for:delegate:)`](data(for_delegate_)~5688fa.md).

## See Also

### Performing asynchronous transfers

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
- [`upload(for:fromFile:)`](upload(for_fromfile_)~73f96f.md) — Convenience method to upload data using a URLRequest, creates and resumes a URLSessionUploadTask internally.
- [`URLSessionTaskDelegate`](../urlsessiontaskdelegate.md) — A protocol that defines methods that URL session instances call on their delegates to handle task-level events.
