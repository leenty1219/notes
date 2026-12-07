---
title: "delegate"
path: /documentation/foundation/nsconnection/delegate-c.property
url: https://developer.apple.com/documentation/foundation/nsconnection/delegate-c.property
kind: property
module: Foundation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# delegate

*Instance Property*

The receiver’s delegate.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```occ
@property (assign, nullable) id<NSConnectionDelegate> delegate;
```

## Discussion

A connection’s delegate can process incoming messages itself instead of letting `NSConnection` object handle them. The delegate can also authenticate messages and accept, deny, or modify new connections.
