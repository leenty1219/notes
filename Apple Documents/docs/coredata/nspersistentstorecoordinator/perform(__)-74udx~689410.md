---
title: "perform(_:)"
path: /documentation/coredata/nspersistentstorecoordinator/perform(_:)-74udx
url: https://developer.apple.com/documentation/coredata/nspersistentstorecoordinator/perform(_:)-74udx
kind: method
module: Core Data
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+"
---

# perform(_:)

*Instance Method*

Executes the provided closure asynchronously on the coordinator’s queue and awaits the result.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+

```swift
@preconcurrency func perform<T>(_ block: @escaping @Sendable () throws -> T) async rethrows -> T
```

## Parameters

- `block`: The closure to execute.

## See Also

### Performing tasks

- [`performAndWait(_:)`](performandwait(__)-15ude~c0f27a.md) — Executes the provided closure on the coordinator’s queue and waits for it to finish.
- [`perform(_:)`](perform(__)-7jqb~c8b83b.md) — Executes the provided closure asynchronously on the coordinator’s queue. *(deprecated)*
- [`performAndWait(_:)`](performandwait(__)-d3kq~608edf.md) — Executes the provided closure on the coordinator’s queue and waits for it to finish. *(deprecated)*
- [`execute(_:with:)`](execute(__with_)~60ab59.md) — Executes the specified request on each of the coordinator’s persistent stores.
