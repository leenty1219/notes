---
title: "withUnsafeSampleBuffer(_:)"
path: /documentation/coremedia/cmreadysamplebuffer/withunsafesamplebuffer(_:)
url: https://developer.apple.com/documentation/coremedia/cmreadysamplebuffer/withunsafesamplebuffer(_:)
kind: method
module: Core Media
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# withUnsafeSampleBuffer(_:)

*Instance Method*

Access the underlying CMSampleBuffer instance.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
func withUnsafeSampleBuffer<R>(_ body: (CMSampleBuffer) throws -> sending R) rethrows -> sending R where R : ~Copyable
```
