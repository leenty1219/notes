---
title: "withLockIfAvailable(_:)"
path: /documentation/os/osallocatedunfairlock/withlockifavailable(_:)-1rp3w
url: https://developer.apple.com/documentation/os/osallocatedunfairlock/withlockifavailable(_:)-1rp3w
kind: method
module: os
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# withLockIfAvailable(_:)

*Instance Method*

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
func withLockIfAvailable<R>(_ body: @Sendable () throws -> R) rethrows -> R? where R : Sendable
```
