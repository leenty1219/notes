---
title: "uploadTask(with:from:)"
path: /documentation/foundation/urlsession/uploadtask(with:from:)
url: https://developer.apple.com/documentation/foundation/urlsession/uploadtask(with:from:)
kind: method
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# uploadTask(with:from:)

*Instance Method*

Creates a task that performs an HTTP request for the specified URL request object and uploads the provided data.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func uploadTask(with request: URLRequest, from bodyData: Data) -> URLSessionUploadTask
```

## Parameters

- `request`: A URL request object that provides the URL, cache policy, request type, and so on. The body stream and body data in this request object are ignored.
- `bodyData`: The body data for the request.

## Return Value

The new session upload task.

## Mentioned in

- [Uploading data to a website](../uploading-data-to-a-website.md)

## Discussion

An HTTP upload request is any request that contains a request body, such as a `POST` or `PUT` request. Upload tasks require you to create a request object so that you can provide metadata for the upload, like HTTP request headers.

After you create the task, you must start it by calling its [`resume()`](../urlsessiontask/resume().md) method. The task calls methods on the session’s delegate to provide you with the upload’s progress, response metadata, response data, and so on.

## See Also

### Adding upload tasks to a session

- [Building a resumable upload server with SwiftNIO](../building-a-resumable-upload-server-with-swiftnio.md) — Support HTTP resumable upload protocol in SwiftNIO by translating resumable uploads to regular uploads.
- [`uploadTask(with:from:completionHandler:)`](uploadtask(with_from_completionhandler_)~102747.md) — Creates a task that performs an HTTP request for the specified URL request object, uploads the provided data, and calls a handler upon completion.
- [`uploadTask(with:fromFile:)`](uploadtask(with_fromfile_)~6b26fe.md) — Creates a task that performs an HTTP request for uploading the specified file.
- [`uploadTask(with:fromFile:completionHandler:)`](uploadtask(with_fromfile_completionhandler_)~0ea544.md) — Creates a task that performs an HTTP request for uploading the specified file, then calls a handler upon completion.
- [`uploadTask(withStreamedRequest:)`](uploadtask(withstreamedrequest_)~8d8153.md) — Creates a task that performs an HTTP request for uploading data based on the specified URL request.
- [`uploadTask(withResumeData:)`](uploadtask(withresumedata_)~eb1944.md) — Creates an upload task from a resume data blob. Requires the server to support the latest resumable uploads Internet-Draft from the HTTP Working Group, found at https://datatracker.ietf.org/doc/draft-ietf-httpbis-resumable-upload/ If res...
- [`uploadTask(withResumeData:completionHandler:)`](uploadtask(withresumedata_completionhandler_)~c1418c.md) — Creates a URLSessionUploadTask from a resume data blob. If resuming from an upload file, the file must still exist and be unmodified.
- [`URLSessionUploadTask`](../urlsessionuploadtask.md) — A URL session task that uploads data to the network in a request body.
- [`URLSessionDataDelegate`](../urlsessiondatadelegate.md) — A protocol that defines methods that URL session instances call on their delegates to handle task-level events specific to data and upload tasks.
