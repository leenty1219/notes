---
title: "withUnsafeBuffer(_:)"
path: /documentation/corevideo/cvbufferrepresentable/withunsafebuffer(_:)
url: https://developer.apple.com/documentation/corevideo/cvbufferrepresentable/withunsafebuffer(_:)
kind: method
module: Core Video
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# withUnsafeBuffer(_:)

*Instance Method*

Access the underlying `Buffer` object. This function should be used to bridge existing code that uses the Buffer type.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
func withUnsafeBuffer<R>(_ body: (Self.Buffer) throws -> sending R) rethrows -> sending R where R : ~Copyable
```
