---
title: "getSpecific(key:)"
path: /documentation/dispatch/dispatchqueue/getspecific(key:)-swift.method
url: https://developer.apple.com/documentation/dispatch/dispatchqueue/getspecific(key:)-swift.method
kind: method
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# getSpecific(key:)

*Instance Method*

Returns the value for the key associated with this dispatch queue.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
@preconcurrency func getSpecific<T>(key: DispatchSpecificKey<T>) -> T? where T : Sendable
```

## Parameters

- `key`: The key associated with the dispatch queue.

## See Also

### Getting and Setting Contextual Data

- [`setSpecific(key:value:)`](setspecific(key_value_)~68fe2d.md) — Sets the key/value data for the specified dispatch queue.
- [`getSpecific(key:)`](getspecific(key_)-swift.type.method~f658b2.md) — Returns the value for the key associated with the current execution context.
- [`DispatchSpecificKey`](../dispatchspecifickey.md) — A key associated with a specific contextual value on a dispatch queue.
