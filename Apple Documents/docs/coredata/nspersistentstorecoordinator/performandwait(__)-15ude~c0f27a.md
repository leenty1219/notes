---
title: "performAndWait(_:)"
path: /documentation/coredata/nspersistentstorecoordinator/performandwait(_:)-15ude
url: https://developer.apple.com/documentation/coredata/nspersistentstorecoordinator/performandwait(_:)-15ude
kind: method
module: Core Data
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+"
---

# performAndWait(_:)

*Instance Method*

Executes the provided closure on the coordinator’s queue and waits for it to finish.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+

```swift
@preconcurrency func performAndWait<T>(_ block: @Sendable () throws -> T) rethrows -> T
```

## Parameters

- `block`: The closure to execute.

## See Also

### Performing tasks

- [`perform(_:)`](perform(__)-74udx~689410.md) — Executes the provided closure asynchronously on the coordinator’s queue and awaits the result.
- [`perform(_:)`](perform(__)-7jqb~c8b83b.md) — Executes the provided closure asynchronously on the coordinator’s queue. *(deprecated)*
- [`performAndWait(_:)`](performandwait(__)-d3kq~608edf.md) — Executes the provided closure on the coordinator’s queue and waits for it to finish. *(deprecated)*
- [`execute(_:with:)`](execute(__with_)~60ab59.md) — Executes the specified request on each of the coordinator’s persistent stores.
