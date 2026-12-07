---
title: "setObjectZone:"
path: /documentation/foundation/nsunarchiver/setobjectzone:
url: https://developer.apple.com/documentation/foundation/nsunarchiver/setobjectzone:
kind: method
module: Foundation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# setObjectZone:

*Instance Method*

Sets the memory zone used to allocate decoded objects.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```occ
- (void) setObjectZone:(NSZone *) zone;
```

## Parameters

- `zone`: The memory zone used to allocate decoded objects.

## Discussion

If `zone` is `nil`, or if this method is never invoked, the default zone is used, as given by `NSDefaultMallocZone()`.

## See Also

### Managing an NSUnarchiver

- [`isAtEnd`](isatend.md) — A Boolean value that indicates whether the receiver has reached the end of the encoded data while decoding. *(deprecated)*
- [`objectZone`](objectzone-c.method.md) — Returns the memory zone used to allocate decoded objects. *(deprecated)*
- [`systemVersion`](systemversion-swift.property.md) — The system version number in effect when the archive was created. *(deprecated)*
