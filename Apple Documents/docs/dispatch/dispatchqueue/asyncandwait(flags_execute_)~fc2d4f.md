---
title: "asyncAndWait(flags:execute:)"
path: /documentation/dispatch/dispatchqueue/asyncandwait(flags:execute:)
url: https://developer.apple.com/documentation/dispatch/dispatchqueue/asyncandwait(flags:execute:)
kind: method
module: Dispatch
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 12.0+, macOS 10.14+, tvOS 12.0+, visionOS, watchOS 5.0+"
---

# asyncAndWait(flags:execute:)

*Instance Method*

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 12.0+, macOS 10.14+, tvOS 12.0+, visionOS, watchOS 5.0+

```swift
func asyncAndWait<T>(flags: DispatchWorkItemFlags, execute work: () throws -> T) rethrows -> T
```
