---
title: "urlSession(_:streamTask:didBecome:outputStream:)"
path: /documentation/foundation/urlsessionstreamdelegate/urlsession(_:streamtask:didbecome:outputstream:)
url: https://developer.apple.com/documentation/foundation/urlsessionstreamdelegate/urlsession(_:streamtask:didbecome:outputstream:)
kind: method
module: Foundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# urlSession(_:streamTask:didBecome:outputStream:)

*Instance Method*

Tells the delegate that the stream task has been completed as a result of the stream task calling the [`captureStreams()`](../urlsessionstreamtask/capturestreams().md) method.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
optional func urlSession(_ session: URLSession, streamTask: URLSessionStreamTask, didBecome inputStream: InputStream, outputStream: OutputStream)
```

## Parameters

- `session`: The session of the stream task that has been completed.
- `streamTask`: The stream task that has been completed.
- `inputStream`: The created input stream. This [`InputStream`](../inputstream.md) object is unopened.
- `outputStream`: The created output stream. This [`OutputStream`](../outputstream.md) object is unopened

## Discussion

This delegate method will only be called after all enqueued reads and writes for the stream task have been completed.
