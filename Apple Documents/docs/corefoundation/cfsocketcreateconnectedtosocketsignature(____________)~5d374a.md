---
title: "CFSocketCreateConnectedToSocketSignature(_:_:_:_:_:_:)"
path: /documentation/corefoundation/cfsocketcreateconnectedtosocketsignature(_:_:_:_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfsocketcreateconnectedtosocketsignature(_:_:_:_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFSocketCreateConnectedToSocketSignature(_:_:_:_:_:_:)

*Function*

Creates a CFSocket object and opens a connection to a remote socket.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFSocketCreateConnectedToSocketSignature(_ allocator: CFAllocator!, _ signature: UnsafePointer<CFSocketSignature>!, _ callBackTypes: CFOptionFlags, _ callout: CFSocketCallBack!, _ context: UnsafePointer<CFSocketContext>!, _ timeout: CFTimeInterval) -> CFSocket!
```

## Parameters

- `allocator`: The allocator to use to allocate memory for the new object. Pass `NULL` or [`kCFAllocatorDefault`](kcfallocatordefault.md) to use the current default allocator.
- `signature`: A [`CFSocketSignature`](cfsocketsignature.md) identifying the communication protocol and address to which the CFSocket object should connect.
- `callBackTypes`: A bitwise-OR combination of the types of socket activity that should cause `callout` to be called. See [`CFSocketCallBackType`](cfsocketcallbacktype.md) for the possible activity values.
- `callout`: The function to call when one of the activities indicated by `callBackTypes` occurs.
- `context`: A structure holding contextual information for the CFSocket object. The function copies the information out of the structure, so the memory pointed to by `context` does not need to persist beyond the function call. Can be `NULL`.
- `timeout`: The time to wait for a connection to succeed. If a negative value is used, this function does not wait for the connection and instead lets the connection attempt happen in the background. If `callBackTypes` includes `kCFSocketConnectCallBack`, you will receive a callback when the background connection succeeds or fails.

## Return Value

The new CFSocket object, or `NULL` if an error occurred. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## See Also

### Creating Sockets

- [`CFSocketCreate(_:_:_:_:_:_:_:)`](cfsocketcreate(______________)~12043e.md) — Creates a CFSocket object of a specified protocol and type.
- [`CFSocketCreateWithNative(_:_:_:_:_:)`](cfsocketcreatewithnative(__________)~f99975.md) — Creates a CFSocket object for a pre-existing native socket.
- [`CFSocketCreateWithSocketSignature(_:_:_:_:_:)`](cfsocketcreatewithsocketsignature(__________)~85423b.md) — Creates a CFSocket object using information from a CFSocketSignature structure.
