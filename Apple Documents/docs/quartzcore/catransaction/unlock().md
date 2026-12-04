---
title: "unlock()"
path: /documentation/quartzcore/catransaction/unlock()
url: https://developer.apple.com/documentation/quartzcore/catransaction/unlock()
kind: method
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# unlock()

*Type Method*

Relinquishes a previously acquired transaction lock.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
class func unlock()
```

## See Also

### Managing Concurrency

- [`lock()`](lock().md) — Attempts to acquire a recursive spin-lock lock, ensuring that returned layer values are valid until unlocked.
