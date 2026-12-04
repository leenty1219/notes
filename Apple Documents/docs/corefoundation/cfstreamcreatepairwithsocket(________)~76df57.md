---
title: "CFStreamCreatePairWithSocket(_:_:_:_:)"
path: /documentation/corefoundation/cfstreamcreatepairwithsocket(_:_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfstreamcreatepairwithsocket(_:_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.1+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)"
---

# CFStreamCreatePairWithSocket(_:_:_:_:)

*Function*

Creates readable and writable streams connected to a socket.

**Availability:** iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.1+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)

```swift
func CFStreamCreatePairWithSocket(_ alloc: CFAllocator!, _ sock: CFSocketNativeHandle, _ readStream: UnsafeMutablePointer<Unmanaged<CFReadStream>?>!, _ writeStream: UnsafeMutablePointer<Unmanaged<CFWriteStream>?>!)
```

## Parameters

- `alloc`: The allocator to use to allocate memory for the new objects. Pass `NULL` or [`kCFAllocatorDefault`](kcfallocatordefault.md) to use the current default allocator.
- `sock`: The pre-existing (and already connected) socket which the socket streams should use.

  > **Important**
>
>  By default, your app is responsible for closing this socket after you close both streams. If you want CFNetwork to take ownership of the socket, set the [`kCFStreamPropertyShouldCloseNativeSocket`](kcfstreampropertyshouldclosenativesocket.md) property of the stream to [`kCFBooleanTrue`](kcfbooleantrue.md).
- `readStream`: Upon return, a readable stream connected to the socket address in `signature`. If you pass `NULL`, this function will not create a readable stream. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).
- `writeStream`: Upon return, a writable stream connected to the socket address in `signature`. If you pass `NULL`, this function will not create a writable stream. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## Discussion

Most properties are shared by both streams. Setting a shared property for one stream automatically sets the property for the other.

## See Also

### Creating Streams

- [`CFStreamCreatePairWithPeerSocketSignature(_:_:_:_:)`](cfstreamcreatepairwithpeersocketsignature(________)~19d9de.md) — Creates readable and writable streams connected to a socket. *(deprecated)*
- [`CFStreamCreatePairWithSocketToHost(_:_:_:_:_:)`](cfstreamcreatepairwithsockettohost(__________)~7d4151.md) — Creates readable and writable streams connected to a TCP/IP port of a particular host. *(deprecated)*
- [`CFStreamCreateBoundPair(_:_:_:_:)`](cfstreamcreateboundpair(________)~c921f0.md) — Creates a bound pair of read and write streams.
- [`CFStreamCreatePairWithSocketToCFHost(_:_:_:_:_:)`](../cfnetwork/cfstreamcreatepairwithsockettocfhost(__________)~6dc6a8.md) — Creates readable and writable streams connected to a given `CFHost` object. *(deprecated)*
- [`CFStreamCreatePairWithSocketToNetService(_:_:_:_:)`](../cfnetwork/cfstreamcreatepairwithsockettonetservice(________)~7a7724.md) — Creates a pair of streams for a CFNetService. *(deprecated)*
