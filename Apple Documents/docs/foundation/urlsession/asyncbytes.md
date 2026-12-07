---
title: "URLSession.AsyncBytes"
path: /documentation/foundation/urlsession/asyncbytes
url: https://developer.apple.com/documentation/foundation/urlsession/asyncbytes
kind: struct
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# URLSession.AsyncBytes

*Structure*

An asynchronous sequence of bytes.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
struct AsyncBytes
```

## Topics

### Adapting textual sequences

- [`AsyncCharacterSequence`](../asynccharactersequence.md) — An asynchronous sequence of characters.
- [`AsyncUnicodeScalarSequence`](../asyncunicodescalarsequence.md) — An asychronous sequence of Unicode scalar values.
- [`AsyncLineSequence`](../asynclinesequence.md) — An asynchronous sequence of lines of text.

### Accessing the URL session task

- [`task`](asyncbytes/task.md) — The URL session task that performs the data transfer.

### Structures

- [`URLSession.AsyncBytes.Iterator`](asyncbytes/iterator.md)

### Type Aliases

- [`URLSession.AsyncBytes.AsyncIterator`](asyncbytes/asynciterator.md)
- [`URLSession.AsyncBytes.Element`](asyncbytes/element.md) — The type of element produced by this asynchronous sequence.

## Relationships

### Conforms To

- [`AsyncSequence`](../../swift/asyncsequence.md) — A type that provides asynchronous, sequential, iterated access to its elements.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Performing asynchronous transfers

- [`bytes(for:delegate:)`](bytes(for_delegate_)~539ea9.md) — Retrieves the contents of a URL based on the specified URL request and delivers an asynchronous sequence of bytes.
- [`bytes(from:delegate:)`](bytes(from_delegate_)~3de4aa.md) — Retrieves the contents of a given URL and delivers an asynchronous sequence of bytes.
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
