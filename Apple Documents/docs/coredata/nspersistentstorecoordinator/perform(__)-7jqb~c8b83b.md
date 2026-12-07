---
title: "perform(_:)"
path: /documentation/coredata/nspersistentstorecoordinator/perform(_:)-7jqb
url: https://developer.apple.com/documentation/coredata/nspersistentstorecoordinator/perform(_:)-7jqb
kind: method
module: Core Data
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# perform(_:)

*Instance Method*

Executes the provided closure asynchronously on the coordinator’s queue.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func perform(_ block: @escaping @Sendable () -> Void)
```

## Parameters

- `block`: The closure to execute.

## See Also

### Performing tasks

- [`perform(_:)`](perform(__)-74udx~689410.md) — Executes the provided closure asynchronously on the coordinator’s queue and awaits the result.
- [`performAndWait(_:)`](performandwait(__)-15ude~c0f27a.md) — Executes the provided closure on the coordinator’s queue and waits for it to finish.
- [`performAndWait(_:)`](performandwait(__)-d3kq~608edf.md) — Executes the provided closure on the coordinator’s queue and waits for it to finish. *(deprecated)*
- [`execute(_:with:)`](execute(__with_)~60ab59.md) — Executes the specified request on each of the coordinator’s persistent stores.
