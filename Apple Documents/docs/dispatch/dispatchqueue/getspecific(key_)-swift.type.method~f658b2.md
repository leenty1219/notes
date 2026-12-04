---
title: "getSpecific(key:)"
path: /documentation/dispatch/dispatchqueue/getspecific(key:)-swift.type.method
url: https://developer.apple.com/documentation/dispatch/dispatchqueue/getspecific(key:)-swift.type.method
kind: method
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# getSpecific(key:)

*Type Method*

Returns the value for the key associated with the current execution context.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
@preconcurrency class func getSpecific<T>(key: DispatchSpecificKey<T>) -> T? where T : Sendable
```

## Parameters

- `key`: The key associated with the dispatch queue.

## See Also

### Getting and Setting Contextual Data

- [`setSpecific(key:value:)`](setspecific(key_value_)~68fe2d.md) — Sets the key/value data for the specified dispatch queue.
- [`getSpecific(key:)`](getspecific(key_)-swift.method~6cc3fa.md) — Returns the value for the key associated with this dispatch queue.
- [`DispatchSpecificKey`](../dispatchspecifickey.md) — A key associated with a specific contextual value on a dispatch queue.
