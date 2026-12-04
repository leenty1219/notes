---
title: "setSpecific(key:value:)"
path: /documentation/dispatch/dispatchqueue/setspecific(key:value:)
url: https://developer.apple.com/documentation/dispatch/dispatchqueue/setspecific(key:value:)
kind: method
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# setSpecific(key:value:)

*Instance Method*

Sets the key/value data for the specified dispatch queue.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
@preconcurrency func setSpecific<T>(key: DispatchSpecificKey<T>, value: T?) where T : Sendable
```

## Parameters

- `key`: The key that you use to identify the data.
- `value`: The data you want to associate with the queue.

## See Also

### Getting and Setting Contextual Data

- [`getSpecific(key:)`](getspecific(key_)-swift.method~6cc3fa.md) — Returns the value for the key associated with this dispatch queue.
- [`getSpecific(key:)`](getspecific(key_)-swift.type.method~f658b2.md) — Returns the value for the key associated with the current execution context.
- [`DispatchSpecificKey`](../dispatchspecifickey.md) — A key associated with a specific contextual value on a dispatch queue.
