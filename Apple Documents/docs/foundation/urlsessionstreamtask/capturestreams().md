---
title: "captureStreams()"
path: /documentation/foundation/urlsessionstreamtask/capturestreams()
url: https://developer.apple.com/documentation/foundation/urlsessionstreamtask/capturestreams()
kind: method
module: Foundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# captureStreams()

*Instance Method*

Completes any already enqueued reads and writes, and then invokes the [`urlSession(_:streamTask:didBecome:outputStream:)`](../urlsessionstreamdelegate/urlsession(__streamtask_didbecome_outputstream_)~fc13b4.md) delegate message.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func captureStreams()
```
