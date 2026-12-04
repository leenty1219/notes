---
title: "objectZone"
path: /documentation/foundation/nsunarchiver/objectzone-c.method
url: https://developer.apple.com/documentation/foundation/nsunarchiver/objectzone-c.method
kind: method
module: Foundation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# objectZone

*Instance Method*

Returns the memory zone used to allocate decoded objects.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```occ
- (NSZone *) objectZone;
```

## Return Value

The memory zone used to allocate decoded objects.

## See Also

### Managing an NSUnarchiver

- [`isAtEnd`](isatend.md) — A Boolean value that indicates whether the receiver has reached the end of the encoded data while decoding. *(deprecated)*
- [`setObjectZone:`](setobjectzone_~109515.md) — Sets the memory zone used to allocate decoded objects. *(deprecated)*
- [`systemVersion`](systemversion-swift.property.md) — The system version number in effect when the archive was created. *(deprecated)*
