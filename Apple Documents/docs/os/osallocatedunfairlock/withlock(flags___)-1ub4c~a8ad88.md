---
title: "withLock(flags:_:)"
path: /documentation/os/osallocatedunfairlock/withlock(flags:_:)-1ub4c
url: https://developer.apple.com/documentation/os/osallocatedunfairlock/withlock(flags:_:)-1ub4c
kind: method
module: os
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# withLock(flags:_:)

*Instance Method*

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
func withLock<R>(flags: OSAllocatedUnfairLockFlags, _ body: @Sendable (inout State) throws -> R) rethrows -> R where R : Sendable
```
