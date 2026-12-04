---
title: "withLockUnchecked(_:)"
path: /documentation/os/osallocatedunfairlock/withlockunchecked(_:)-7qywq
url: https://developer.apple.com/documentation/os/osallocatedunfairlock/withlockunchecked(_:)-7qywq
kind: method
module: os
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# withLockUnchecked(_:)

*Instance Method*

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
func withLockUnchecked<R>(_ body: (inout State) throws -> R) rethrows -> R
```
