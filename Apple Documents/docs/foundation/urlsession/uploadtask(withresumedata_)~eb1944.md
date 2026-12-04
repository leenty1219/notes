---
title: "uploadTask(withResumeData:)"
path: /documentation/foundation/urlsession/uploadtask(withresumedata:)
url: https://developer.apple.com/documentation/foundation/urlsession/uploadtask(withresumedata:)
kind: method
module: Foundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# uploadTask(withResumeData:)

*Instance Method*

Creates an upload task from a resume data blob. Requires the server to support the latest resumable uploads Internet-Draft from the HTTP Working Group, found at https://datatracker.ietf.org/doc/draft-ietf-httpbis-resumable-upload/ If resuming from an upload file, the file must still exist and be unmodified. If the upload cannot be successfully resumed, URLSession:task:didCompleteWithError: will be called.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
func uploadTask(withResumeData resumeData: Data) -> URLSessionUploadTask
```

## Parameters

- `resumeData`: Resume data blob from an incomplete upload, such as data returned by the cancelByProducingResumeData: method.

## Return Value

A new session upload task, or nil if the resumeData is invalid.

## Mentioned in

- [Pausing and resuming uploads](../pausing-and-resuming-uploads.md)

## See Also

### Adding upload tasks to a session

- [Building a resumable upload server with SwiftNIO](../building-a-resumable-upload-server-with-swiftnio.md) — Support HTTP resumable upload protocol in SwiftNIO by translating resumable uploads to regular uploads.
- [`uploadTask(with:from:)`](uploadtask(with_from_)~0628bc.md) — Creates a task that performs an HTTP request for the specified URL request object and uploads the provided data.
- [`uploadTask(with:from:completionHandler:)`](uploadtask(with_from_completionhandler_)~102747.md) — Creates a task that performs an HTTP request for the specified URL request object, uploads the provided data, and calls a handler upon completion.
- [`uploadTask(with:fromFile:)`](uploadtask(with_fromfile_)~6b26fe.md) — Creates a task that performs an HTTP request for uploading the specified file.
- [`uploadTask(with:fromFile:completionHandler:)`](uploadtask(with_fromfile_completionhandler_)~0ea544.md) — Creates a task that performs an HTTP request for uploading the specified file, then calls a handler upon completion.
- [`uploadTask(withStreamedRequest:)`](uploadtask(withstreamedrequest_)~8d8153.md) — Creates a task that performs an HTTP request for uploading data based on the specified URL request.
- [`uploadTask(withResumeData:completionHandler:)`](uploadtask(withresumedata_completionhandler_)~c1418c.md) — Creates a URLSessionUploadTask from a resume data blob. If resuming from an upload file, the file must still exist and be unmodified.
- [`URLSessionUploadTask`](../urlsessionuploadtask.md) — A URL session task that uploads data to the network in a request body.
- [`URLSessionDataDelegate`](../urlsessiondatadelegate.md) — A protocol that defines methods that URL session instances call on their delegates to handle task-level events specific to data and upload tasks.
