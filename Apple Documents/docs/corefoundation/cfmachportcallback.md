---
title: "CFMachPortCallBack"
path: /documentation/corefoundation/cfmachportcallback
url: https://developer.apple.com/documentation/corefoundation/cfmachportcallback
kind: typealias
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFMachPortCallBack

*Type Alias*

Callback invoked to process a message received on a CFMachPort object.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
typealias CFMachPortCallBack = (CFMachPort?, UnsafeMutableRawPointer?, CFIndex, UnsafeMutableRawPointer?) -> Void
```

## Parameters

- `port`: The CFMachPort object on which the message `msg` was received.
- `msg`: The Mach message received on `port`. The pointer is to a `mach_msg_header_t` structure.
- `size`: Size of the Mach message `msg`, excluding the message trailer.
- `info`: The `info` member of the [`CFMachPortContext`](cfmachportcontext.md) structure used when creating `port`.

## Discussion

You specify this callback when creating a CFMachPort object with either [`CFMachPortCreate(_:_:_:_:)`](cfmachportcreate(________)~a4e7ba.md) or [`CFMachPortCreateWithPort(_:_:_:_:_:)`](cfmachportcreatewithport(__________)~64aa66.md). To receive messages on a CFMachPort object (and have this callback invoked), you must create a run loop source for the port and add it to a run loop.

## See Also

### Callbacks

- [`CFMachPortInvalidationCallBack`](cfmachportinvalidationcallback.md) — Callback invoked when a CFMachPort object is invalidated.
