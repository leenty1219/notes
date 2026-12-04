---
title: "makeUserDataReplaceSource(queue:)"
path: /documentation/dispatch/dispatchsource/makeuserdatareplacesource(queue:)
url: https://developer.apple.com/documentation/dispatch/dispatchsource/makeuserdatareplacesource(queue:)
kind: method
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# makeUserDataReplaceSource(queue:)

*Type Method*

Creates a new dispatch source object that you use to track custom app data.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
class func makeUserDataReplaceSource(queue: DispatchQueue? = nil) -> any DispatchSourceUserDataReplace
```

## Parameters

- `queue`: The dispatch queue to use when executing the installed handlers.

## Return Value

A dispatch source object that conforms to the [`DispatchSourceUserDataReplace`](../dispatchsourceuserdatareplace.md) protocol.

## Discussion

After creating the dispatch source, use the methods of the [`DispatchSourceProtocol`](../dispatchsourceprotocol.md) protocol to install the event handlers you need. The returned dispatch source is in the inactive state initially. When you are ready to begin processing events, call its [`activate()`](../dispatchobject/activate().md) method.

## See Also

### Creating a Custom Source

- [`makeUserDataAddSource(queue:)`](makeuserdataaddsource(queue_)~c55f8f.md) — Creates a new dispatch source object that you use to coalesce custom app data using an AND operator.
- [`makeUserDataOrSource(queue:)`](makeuserdataorsource(queue_)~29bf10.md) — Creates a new dispatch source object that you use to coalesce custom app data using an OR operator.
- [`DispatchSourceUserDataAdd`](../dispatchsourceuserdataadd.md) — A dispatch source that coalesces data you provide using an AND operation.
- [`DispatchSourceUserDataOr`](../dispatchsourceuserdataor.md) — A dispatch source that coalesces data you provide using an OR operation.
- [`DispatchSourceUserDataReplace`](../dispatchsourceuserdatareplace.md) — A dispatch source that replaces any pending data with the new value you provide.
