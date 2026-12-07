---
title: "CVDisplayLinkRetain"
path: /documentation/corevideo/cvdisplaylinkretain
url: https://developer.apple.com/documentation/corevideo/cvdisplaylinkretain
kind: func
module: Core Video
platforms: "Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.4+ (deprecated 15.0)"
---

# CVDisplayLinkRetain

*Function*

Retains a display link.

**Availability:** Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.4+ (deprecated 15.0)

```occ
extern CVDisplayLinkRefCVDisplayLinkRetain(CVDisplayLinkRef displayLink);
```

## Parameters

- `displayLink`: The display link to be retained. This function is `NULL`-safe.

## Return Value

For convenience, this function returns the retained display link if successful.

## See Also

### Retaining and Releasing Display Links

- [`CVDisplayLinkRelease`](cvdisplaylinkrelease.md) — Releases a display link. *(deprecated)*
