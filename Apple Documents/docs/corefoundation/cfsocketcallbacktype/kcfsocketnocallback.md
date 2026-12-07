---
title: "kCFSocketNoCallBack"
path: /documentation/corefoundation/cfsocketcallbacktype/kcfsocketnocallback
url: https://developer.apple.com/documentation/corefoundation/cfsocketcallbacktype/kcfsocketnocallback
kind: case
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# kCFSocketNoCallBack

*Enumeration Case*

No callback should be made for any activity.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```occ
kCFSocketNoCallBack
```

## See Also

### Constants

- [`readCallBack`](readcallback.md) — The callback is called when data is available to be read or a new connection is waiting to be accepted. The data is not automatically read; the callback must read the data itself.
- [`acceptCallBack`](acceptcallback.md) — New connections will be automatically accepted and the callback is called with the data argument being a pointer to a [`CFSocketNativeHandle`](../cfsocketnativehandle.md) of the child socket. This callback is usable only with listening s...
- [`dataCallBack`](datacallback.md) — Incoming data will be read in chunks in the background and the callback is called with the data argument being a CFData object containing the read data.
- [`connectCallBack`](connectcallback.md)
- [`writeCallBack`](writecallback.md) — The callback is called when the socket is writable. This callback type may be useful when large amounts of data are being sent rapidly over the socket and you want a notification when there is space in the kernel buffers for more data.
