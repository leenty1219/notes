---
title: "withLock(_:)"
path: /documentation/os/osallocatedunfairlock/withlock(_:)-hple
url: https://developer.apple.com/documentation/os/osallocatedunfairlock/withlock(_:)-hple
kind: method
module: os
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# withLock(_:)

*Instance Method*

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
func withLock<R>(_ body: @Sendable () throws -> R) rethrows -> R where R : Sendable
```
