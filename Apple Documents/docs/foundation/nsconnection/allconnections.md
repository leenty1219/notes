---
title: "allConnections"
path: /documentation/foundation/nsconnection/allconnections
url: https://developer.apple.com/documentation/foundation/nsconnection/allconnections
kind: method
module: Foundation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# allConnections

*Type Method*

Returns all valid `NSConnection` objects in the process.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```occ
+ (NSArray<NSConnection *> *) allConnections;
```

## Return Value

An array containing all valid `NSConnection` objects in the process.

## See Also

### Related Documentation

- [`valid`](valid.md) — A Boolean value that indicates whether the receiver is known to be valid. *(deprecated)*
