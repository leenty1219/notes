---
title: "try()"
path: /documentation/foundation/nsrecursivelock/try()
url: https://developer.apple.com/documentation/foundation/nsrecursivelock/try()
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# try()

*Instance Method*

Attempts to acquire a lock, and immediately returns a Boolean value that indicates whether the attempt was successful.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func `try`() -> Bool
```

## Return Value

[`true`](../../swift/true.md) if successful, otherwise [`false`](../../swift/false.md).

## See Also

### Acquiring a Lock

- [`lock(before:)`](lock(before_)~9aa4d2.md) — Attempts to acquire a lock before a given date.
