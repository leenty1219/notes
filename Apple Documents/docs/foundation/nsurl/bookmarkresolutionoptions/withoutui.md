---
title: "withoutUI"
path: /documentation/foundation/nsurl/bookmarkresolutionoptions/withoutui
url: https://developer.apple.com/documentation/foundation/nsurl/bookmarkresolutionoptions/withoutui
kind: property
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# withoutUI

*Type Property*

Specifies that no UI feedback should accompany resolution of the bookmark data.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var withoutUI: NSURL.BookmarkResolutionOptions { get }
```

## See Also

### Constants

- [`withoutMounting`](withoutmounting.md) — Specifies that no volume should be mounted during resolution of the bookmark data.
- [`withSecurityScope`](withsecurityscope.md) — Specifies that the security scope, applied to the bookmark when it was created, should be used during resolution of the bookmark data.
- [`withoutImplicitStartAccessing`](withoutimplicitstartaccessing.md) — A property that specifies that resolution doesn’t implicitly start accessing the ephemeral security-scoped resource.
