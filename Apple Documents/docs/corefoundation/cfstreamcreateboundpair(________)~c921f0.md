---
title: "CFStreamCreateBoundPair(_:_:_:_:)"
path: /documentation/corefoundation/cfstreamcreateboundpair(_:_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfstreamcreateboundpair(_:_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFStreamCreateBoundPair(_:_:_:_:)

*Function*

Creates a bound pair of read and write streams.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFStreamCreateBoundPair(_ alloc: CFAllocator!, _ readStream: UnsafeMutablePointer<Unmanaged<CFReadStream>?>!, _ writeStream: UnsafeMutablePointer<Unmanaged<CFWriteStream>?>!, _ transferBufferSize: CFIndex)
```

## Parameters

- `alloc`: The allocator to use to allocate memory for the new objects. Pass [`kCFAllocatorDefault`](kcfallocatordefault.md) or `NULL` to use the current default allocator.
- `readStream`: On return, contains a readable stream. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).
- `writeStream`: On return, contains a writable stream. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).
- `transferBufferSize`: The size of the buffer, in bytes, used to transfer data from `readStream` to `writeStream`.

## Discussion

The created streams are bound to one another, such that any data written to `writeStream` is received by `readStream`.

## See Also

### Related Documentation

- [`getBoundStreams(withBufferSize:inputStream:outputStream:)`](../foundation/stream/getboundstreams(withbuffersize_inputstream_outputstream_)~4f62fb.md) — Creates and returns by reference a bound pair of input and output streams.

### Creating Streams

- [`CFStreamCreatePairWithPeerSocketSignature(_:_:_:_:)`](cfstreamcreatepairwithpeersocketsignature(________)~19d9de.md) — Creates readable and writable streams connected to a socket. *(deprecated)*
- [`CFStreamCreatePairWithSocketToHost(_:_:_:_:_:)`](cfstreamcreatepairwithsockettohost(__________)~7d4151.md) — Creates readable and writable streams connected to a TCP/IP port of a particular host. *(deprecated)*
- [`CFStreamCreatePairWithSocket(_:_:_:_:)`](cfstreamcreatepairwithsocket(________)~76df57.md) — Creates readable and writable streams connected to a socket. *(deprecated)*
- [`CFStreamCreatePairWithSocketToCFHost(_:_:_:_:_:)`](../cfnetwork/cfstreamcreatepairwithsockettocfhost(__________)~6dc6a8.md) — Creates readable and writable streams connected to a given `CFHost` object. *(deprecated)*
- [`CFStreamCreatePairWithSocketToNetService(_:_:_:_:)`](../cfnetwork/cfstreamcreatepairwithsockettonetservice(________)~7a7724.md) — Creates a pair of streams for a CFNetService. *(deprecated)*
