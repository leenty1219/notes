---
title: "isBycopy"
path: /documentation/foundation/nsportcoder/isbycopy
url: https://developer.apple.com/documentation/foundation/nsportcoder/isbycopy
kind: method
module: Foundation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# isBycopy

*Instance Method*

Returns a Boolean value that indicates whether the receiver is encoding an object by copying it.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```occ
- (BOOL) isBycopy;
```

## Return Value

[`true`](../../swift/true.md) if the receiver is encoding an object by copying it, [`false`](../../swift/false.md) if it expects a proxy.

## Discussion

See [Distributed Objects Programming Topics](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/DistrObjects/DistrObjects.html#//apple_ref/doc/uid/10000102i) for more information.

## See Also

### Checking for Encoding

- [`isByref`](isbyref.md) — Returns a Boolean value that indicates whether the receiver is encoding an object by reference. *(deprecated)*
