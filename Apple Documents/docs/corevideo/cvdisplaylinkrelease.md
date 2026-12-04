---
title: "CVDisplayLinkRelease"
path: /documentation/corevideo/cvdisplaylinkrelease
url: https://developer.apple.com/documentation/corevideo/cvdisplaylinkrelease
kind: func
module: Core Video
platforms: "Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.4+ (deprecated 15.0)"
---

# CVDisplayLinkRelease

*Function*

Releases a display link.

**Availability:** Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.4+ (deprecated 15.0)

```occ
extern void CVDisplayLinkRelease(CVDisplayLinkRef displayLink);
```

## Parameters

- `displayLink`: The display link to release. This function is `NULL`-safe.

## See Also

### Retaining and Releasing Display Links

- [`CVDisplayLinkRetain`](cvdisplaylinkretain.md) — Retains a display link. *(deprecated)*
