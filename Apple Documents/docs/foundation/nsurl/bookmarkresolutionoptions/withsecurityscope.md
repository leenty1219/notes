---
title: "withSecurityScope"
path: /documentation/foundation/nsurl/bookmarkresolutionoptions/withsecurityscope
url: https://developer.apple.com/documentation/foundation/nsurl/bookmarkresolutionoptions/withsecurityscope
kind: property
module: Foundation
platforms: "macOS 10.7+"
---

# withSecurityScope

*Type Property*

Specifies that the security scope, applied to the bookmark when it was created, should be used during resolution of the bookmark data.

**Availability:** macOS 10.7+

```swift
static var withSecurityScope: NSURL.BookmarkResolutionOptions { get }
```

## See Also

### Constants

- [`withoutUI`](withoutui.md) — Specifies that no UI feedback should accompany resolution of the bookmark data.
- [`withoutMounting`](withoutmounting.md) — Specifies that no volume should be mounted during resolution of the bookmark data.
- [`withoutImplicitStartAccessing`](withoutimplicitstartaccessing.md) — A property that specifies that resolution doesn’t implicitly start accessing the ephemeral security-scoped resource.
