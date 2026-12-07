---
title: "withLockIfAvailableUnchecked(_:)"
path: /documentation/os/osallocatedunfairlock/withlockifavailableunchecked(_:)-6gji7
url: https://developer.apple.com/documentation/os/osallocatedunfairlock/withlockifavailableunchecked(_:)-6gji7
kind: method
module: os
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# withLockIfAvailableUnchecked(_:)

*Instance Method*

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
func withLockIfAvailableUnchecked<R>(_ body: () throws -> R) rethrows -> R?
```
