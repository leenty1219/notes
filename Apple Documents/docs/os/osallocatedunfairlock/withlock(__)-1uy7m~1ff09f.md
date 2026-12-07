---
title: "withLock(_:)"
path: /documentation/os/osallocatedunfairlock/withlock(_:)-1uy7m
url: https://developer.apple.com/documentation/os/osallocatedunfairlock/withlock(_:)-1uy7m
kind: method
module: os
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# withLock(_:)

*Instance Method*

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
func withLock<R>(_ body: @Sendable (inout State) throws -> R) rethrows -> R where R : Sendable
```
