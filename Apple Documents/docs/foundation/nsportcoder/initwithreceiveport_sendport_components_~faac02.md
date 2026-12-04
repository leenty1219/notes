---
title: "initWithReceivePort:sendPort:components:"
path: /documentation/foundation/nsportcoder/initwithreceiveport:sendport:components:
url: https://developer.apple.com/documentation/foundation/nsportcoder/initwithreceiveport:sendport:components:
kind: method
module: Foundation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.7)"
---

# initWithReceivePort:sendPort:components:

*Instance Method*

Initializes and returns an `NSPortCoder` object.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.7)

```occ
- (id) initWithReceivePort:(NSPort *) rcvPort sendPort:(NSPort *) sndPort components:(NSArray *) comps;
```

## Parameters

- `rcvPort`: The receive port.
- `sndPort`: The send port.
- `comps`: An array containing an encoded distributed objects message.

## Discussion

Initializes a newly allocated `NSPortCoder` object connected to the communication ports `rcvPort` and `sndPort`, with an encoded distributed objects message stored in `comps`.

## See Also

### Related Documentation

- [`dispatch`](dispatch.md) — Processes and acts upon the distributed object message with which the receiver was initialized. *(deprecated)*

### Creating an NSPortCoder Object

- [`portCoderWithReceivePort:sendPort:components:`](portcoderwithreceiveport_sendport_components_~538bd6.md) — Creates and returns a new `NSPortCoder` object. *(deprecated)*
