---
title: "CFMachPortInvalidate(_:)"
path: /documentation/corefoundation/cfmachportinvalidate(_:)
url: https://developer.apple.com/documentation/corefoundation/cfmachportinvalidate(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFMachPortInvalidate(_:)

*Function*

Invalidates a CFMachPort object, stopping it from receiving any more messages.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFMachPortInvalidate(_ port: CFMachPort!)
```

## Parameters

- `port`: The CFMachPort object to invalidate.

## Discussion

Invalidating a CFMachPort object prevents the port from ever receiving any more messages. The CFMachPort object is not deallocated, though. If the port has not already been invalidated, the port’s invalidation callback function is invoked, if one has been set with [`CFMachPortSetInvalidationCallBack(_:_:)`](cfmachportsetinvalidationcallback(____)~d40062.md). The [`CFMachPortContext`](cfmachportcontext.md)  `info` information for `port` is also released, if a release callback was specified in the port’s context structure. Finally, if a run loop source was created for `port`, the run loop source is invalidated, as well.

If the underlying Mach port is destroyed, the CFMachPort object is automatically invalidated.

## See Also

### Configuring a CFMachPort Object

- [`CFMachPortCreateRunLoopSource(_:_:_:)`](cfmachportcreaterunloopsource(______)~449ee3.md) — Creates a CFRunLoopSource object for a CFMachPort object.
- [`CFMachPortSetInvalidationCallBack(_:_:)`](cfmachportsetinvalidationcallback(____)~d40062.md) — Sets the callback function invoked when a CFMachPort object is invalidated.
