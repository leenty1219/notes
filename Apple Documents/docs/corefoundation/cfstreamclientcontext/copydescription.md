---
title: "copyDescription"
path: /documentation/corefoundation/cfstreamclientcontext/copydescription
url: https://developer.apple.com/documentation/corefoundation/cfstreamclientcontext/copydescription
kind: property
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# copyDescription

*Instance Property*

A copy description callback for your program-defined `info` pointer. Can be `NULL`.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var copyDescription: ((UnsafeMutableRawPointer?) -> Unmanaged<CFString>?)!
```
