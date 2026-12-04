---
title: "asyncAndWait(execute:)"
path: /documentation/dispatch/dispatchqueue/asyncandwait(execute:)-52p9n
url: https://developer.apple.com/documentation/dispatch/dispatchqueue/asyncandwait(execute:)-52p9n
kind: method
module: Dispatch
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 12.0+, macOS 10.14+, tvOS 12.0+, visionOS, watchOS 5.0+"
---

# asyncAndWait(execute:)

*Instance Method*

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 12.0+, macOS 10.14+, tvOS 12.0+, visionOS, watchOS 5.0+

```swift
func asyncAndWait<T>(execute work: () throws -> T) rethrows -> T
```
