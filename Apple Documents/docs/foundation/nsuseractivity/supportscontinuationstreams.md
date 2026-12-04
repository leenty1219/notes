---
title: "supportsContinuationStreams"
path: /documentation/foundation/nsuseractivity/supportscontinuationstreams
url: https://developer.apple.com/documentation/foundation/nsuseractivity/supportscontinuationstreams
kind: property
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# supportsContinuationStreams

*Instance Property*

A Boolean value that determines whether the continuing app can request streams to be opened back to the originating app.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var supportsContinuationStreams: Bool { get set }
```

## Discussion

If the value of this property is [`true`](../../swift/true.md), the continuing app can connect back to the originating app for more information using streams. The default value of this property is [`false`](../../swift/false.md). It can dynamically be set to [`true`](../../swift/true.md) to selectively support continuation streams based on the state of the user activity.

## See Also

### Working with continuation streams

- [`getContinuationStreams(completionHandler:)`](getcontinuationstreams(completionhandler_)~92785c.md) — Requests streams back to the originating app.
