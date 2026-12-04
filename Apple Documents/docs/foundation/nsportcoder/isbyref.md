---
title: "isByref"
path: /documentation/foundation/nsportcoder/isbyref
url: https://developer.apple.com/documentation/foundation/nsportcoder/isbyref
kind: method
module: Foundation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# isByref

*Instance Method*

Returns a Boolean value that indicates whether the receiver is encoding an object by reference.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```occ
- (BOOL) isByref;
```

## Return Value

[`true`](../../swift/true.md) if the receiver is encoding an object `byref`, [`false`](../../swift/false.md) if it expects a copy.

## Discussion

See [Distributed Objects Programming Topics](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/DistrObjects/DistrObjects.html#//apple_ref/doc/uid/10000102i) for more information.

## See Also

### Checking for Encoding

- [`isBycopy`](isbycopy.md) — Returns a Boolean value that indicates whether the receiver is encoding an object by copying it. *(deprecated)*
