---
title: "portCoderWithReceivePort:sendPort:components:"
path: /documentation/foundation/nsportcoder/portcoderwithreceiveport:sendport:components:
url: https://developer.apple.com/documentation/foundation/nsportcoder/portcoderwithreceiveport:sendport:components:
kind: method
module: Foundation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.7)"
---

# portCoderWithReceivePort:sendPort:components:

*Type Method*

Creates and returns a new `NSPortCoder` object.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.7)

```occ
+ (id) portCoderWithReceivePort:(NSPort *) rcvPort sendPort:(NSPort *) sndPort components:(NSArray *) comps;
```

## Parameters

- `rcvPort`: The receiver port.
- `sndPort`: The send port.
- `comps`: An array containing an encoded distributed objects message.

## Return Value

A new `NSPortCoder` object connected to the communication ports `rcvPort` and `sndPort`, with an encoded distributed objects message stored in `comps`.

## See Also

### Related Documentation

- [`dispatch`](dispatch.md) — Processes and acts upon the distributed object message with which the receiver was initialized. *(deprecated)*
- [Distributed Objects Programming Topics](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/DistrObjects/DistrObjects.html#//apple_ref/doc/uid/10000102i)

### Creating an NSPortCoder Object

- [`initWithReceivePort:sendPort:components:`](initwithreceiveport_sendport_components_~faac02.md) — Initializes and returns an `NSPortCoder` object. *(deprecated)*
