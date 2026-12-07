---
title: "withUnsafeBuffer(_:)"
path: /documentation/corevideo/cvreadonlypixelbuffer/withunsafebuffer(_:)
url: https://developer.apple.com/documentation/corevideo/cvreadonlypixelbuffer/withunsafebuffer(_:)
kind: method
module: Core Video
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# withUnsafeBuffer(_:)

*Instance Method*

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
final func withUnsafeBuffer<R>(_ body: (CVPixelBuffer) throws -> sending R) rethrows -> sending R
```
