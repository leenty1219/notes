---
title: "lock(before:)"
path: /documentation/foundation/nslock/lock(before:)
url: https://developer.apple.com/documentation/foundation/nslock/lock(before:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# lock(before:)

*Instance Method*

Attempts to acquire a lock before a given time and returns a Boolean value indicating whether the attempt was successful.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func lock(before limit: Date) -> Bool
```

## Parameters

- `limit`: The time limit for attempting to acquire a lock.

## Return Value

[`true`](../../swift/true.md) if the lock is acquired before `limit`, otherwise [`false`](../../swift/false.md).

## Discussion

The thread is blocked until the receiver acquires the lock or `limit` is reached.

## See Also

### Related Documentation

- [Threading Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/Multithreading/Introduction/Introduction.html#//apple_ref/doc/uid/10000057i)

### Acquiring a Lock

- [`try()`](try().md) — Attempts to acquire a lock and immediately returns a Boolean value that indicates whether the attempt was successful.
