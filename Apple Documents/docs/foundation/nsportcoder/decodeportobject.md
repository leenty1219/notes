---
title: "decodePortObject"
path: /documentation/foundation/nsportcoder/decodeportobject
url: https://developer.apple.com/documentation/foundation/nsportcoder/decodeportobject
kind: method
module: Foundation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# decodePortObject

*Instance Method*

Decodes and returns an `NSPort` object that was previously encoded with any of the general `encode...Object:` messages.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```occ
- (NSPort *) decodePortObject;
```

## Return Value

An `NSPort` object that was previously encoded with any of the general `encode...Object:` messages.

## Discussion

This method is primarily for use by `NSPort` objects themselves—you can always use [`decodeObject()`](../nscoder/decodeobject().md) to decode any object.

`NSPort` invokes this method in its [`init(coder:)`](../nscoding/init(coder_)~4dd5ba.md) method so the appropriate kernel information for the port can be decoded. A subclass of `NSPortCoder` shouldn’t decode an `NSPort` by sending it an [`init(coder:)`](../nscoding/init(coder_)~4dd5ba.md) message. See [Subclassing NSCoder](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/Archiving/Articles/subclassing.html#//apple_ref/doc/uid/20000951) for more information.

## See Also

### Encoding NSPort Objects

- [`encodePortObject:`](encodeportobject_~4b2d34.md) — Encodes a given port so it can be properly reconstituted in the receiving process or thread. *(deprecated)*
