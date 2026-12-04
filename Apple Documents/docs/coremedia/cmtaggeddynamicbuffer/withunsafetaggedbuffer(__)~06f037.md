---
title: "withUnsafeTaggedBuffer(_:)"
path: /documentation/coremedia/cmtaggeddynamicbuffer/withunsafetaggedbuffer(_:)
url: https://developer.apple.com/documentation/coremedia/cmtaggeddynamicbuffer/withunsafetaggedbuffer(_:)
kind: method
module: Core Media
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# withUnsafeTaggedBuffer(_:)

*Instance Method*

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
func withUnsafeTaggedBuffer<R>(_ body: (CMTaggedBuffer) throws -> sending R) rethrows -> sending R
```
