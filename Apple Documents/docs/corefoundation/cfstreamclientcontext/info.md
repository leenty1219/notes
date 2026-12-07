---
title: "info"
path: /documentation/corefoundation/cfstreamclientcontext/info
url: https://developer.apple.com/documentation/corefoundation/cfstreamclientcontext/info
kind: property
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# info

*Instance Property*

An arbitrary pointer to program-defined data, which can be associated with the client. This pointer is passed to the callbacks defined in the context and to the client callback function [`CFReadStreamClientCallBack`](../cfreadstreamclientcallback.md).

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var info: UnsafeMutableRawPointer!
```
