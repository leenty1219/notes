---
title: "activate()"
path: /documentation/dispatch/dispatchobject/activate()
url: https://developer.apple.com/documentation/dispatch/dispatchobject/activate()
kind: method
module: Dispatch
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# activate()

*Instance Method*

Activates the dispatch object.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
func activate()
```

## Discussion

Once a dispatch object has been activated, it cannot change its target queue.

## See Also

### Activating, Suspending, and Resuming

- [`resume()`](resume().md) — Resumes the invocation of block objects on a dispatch object.
- [`suspend()`](suspend().md) — Suspends the invocation of block objects on a dispatch object.
