---
title: "release"
path: /documentation/corefoundation/cfrunloopobservercontext/release
url: https://developer.apple.com/documentation/corefoundation/cfrunloopobservercontext/release
kind: property
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# release

*Instance Property*

A release callback for your program-defined `info` pointer. Can be `NULL`.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var release: ((UnsafeRawPointer?) -> Void)!
```
