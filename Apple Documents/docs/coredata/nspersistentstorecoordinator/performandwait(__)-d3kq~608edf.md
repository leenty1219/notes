---
title: "performAndWait(_:)"
path: /documentation/coredata/nspersistentstorecoordinator/performandwait(_:)-d3kq
url: https://developer.apple.com/documentation/coredata/nspersistentstorecoordinator/performandwait(_:)-d3kq
kind: method
module: Core Data
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# performAndWait(_:)

*Instance Method*

Executes the provided closure on the coordinator’s queue and waits for it to finish.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func performAndWait(_ block: @Sendable () -> Void)
```

## Parameters

- `block`: The closure to execute.

## See Also

### Performing tasks

- [`perform(_:)`](perform(__)-74udx~689410.md) — Executes the provided closure asynchronously on the coordinator’s queue and awaits the result.
- [`performAndWait(_:)`](performandwait(__)-15ude~c0f27a.md) — Executes the provided closure on the coordinator’s queue and waits for it to finish.
- [`perform(_:)`](perform(__)-7jqb~c8b83b.md) — Executes the provided closure asynchronously on the coordinator’s queue. *(deprecated)*
- [`execute(_:with:)`](execute(__with_)~60ab59.md) — Executes the specified request on each of the coordinator’s persistent stores.
