---
title: "withUnsafeBytes(_:)"
path: /documentation/coremedia/cmreadonlydatablockbuffer/blockregion/withunsafebytes(_:)
url: https://developer.apple.com/documentation/coremedia/cmreadonlydatablockbuffer/blockregion/withunsafebytes(_:)
kind: method
module: Core Media
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# withUnsafeBytes(_:)

*Instance Method*

Calls the given closure with a pointer to the underlying bytes of the region’s contiguous storage.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
func withUnsafeBytes<ResultType>(_ body: (UnsafeRawBufferPointer) throws -> ResultType) rethrows -> ResultType
```
