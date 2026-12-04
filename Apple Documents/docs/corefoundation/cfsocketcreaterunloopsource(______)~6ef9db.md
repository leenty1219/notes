---
title: "CFSocketCreateRunLoopSource(_:_:_:)"
path: /documentation/corefoundation/cfsocketcreaterunloopsource(_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfsocketcreaterunloopsource(_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFSocketCreateRunLoopSource(_:_:_:)

*Function*

Creates a CFRunLoopSource object for a CFSocket object.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFSocketCreateRunLoopSource(_ allocator: CFAllocator!, _ s: CFSocket!, _ order: CFIndex) -> CFRunLoopSource!
```

## Parameters

- `allocator`: The allocator to use to allocate memory for the new object. Pass `NULL` or [`kCFAllocatorDefault`](kcfallocatordefault.md) to use the current default allocator.
- `s`: The CFSocket object for which to create a run loop source.
- `order`: A priority index indicating the order in which run loop sources are processed. When multiple run loop sources are firing in a single pass through the run loop, the sources are processed in increasing order of this parameter. If the run loop is set to process only one source per loop, only the highest priority source, the one with the lowest `order` value, is processed.

## Return Value

The new CFRunLoopSource object for `s`. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## Discussion

The run loop source is not automatically added to a run loop. To add the source to a run loop, use [`CFRunLoopAddSource(_:_:_:)`](cfrunloopaddsource(______)~59c1ff.md).

## See Also

### Using Sockets

- [`CFSocketConnectToAddress(_:_:_:)`](cfsocketconnecttoaddress(______)~7a72a5.md) — Opens a connection to a remote socket.
- [`CFSocketGetTypeID()`](cfsocketgettypeid().md) — Returns the type identifier for the CFSocket opaque type.
- [`CFSocketInvalidate(_:)`](cfsocketinvalidate(__)~eebe67.md) — Invalidates a CFSocket object, stopping it from sending or receiving any more messages.
- [`CFSocketIsValid(_:)`](cfsocketisvalid(__)~45e656.md) — Returns a Boolean value that indicates whether a CFSocket object is valid and able to send or receive messages.
- [`CFSocketSendData(_:_:_:_:)`](cfsocketsenddata(________)~46f0ba.md) — Sends data over a CFSocket object.
