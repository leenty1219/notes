---
title: "connection"
path: /documentation/foundation/nsportcoder/connection
url: https://developer.apple.com/documentation/foundation/nsportcoder/connection
kind: method
module: Foundation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.7)"
---

# connection

*Instance Method*

Returns the `NSConnection` object that uses the receiver.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.7)

```occ
- (NSConnection *) connection;
```

## Return Value

The `NSConnection` object that uses the receiver. In an object’s [`encode(with:)`](../nscoding/encode(with_)~108736.md) method, this is the sending (server) connection. In [`init(coder:)`](../nscoding/init(coder_)~4dd5ba.md) this is the receiving (client) connection.
