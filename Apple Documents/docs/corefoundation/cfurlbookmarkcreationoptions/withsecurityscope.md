---
title: "withSecurityScope"
path: /documentation/corefoundation/cfurlbookmarkcreationoptions/withsecurityscope
url: https://developer.apple.com/documentation/corefoundation/cfurlbookmarkcreationoptions/withsecurityscope
kind: property
module: Core Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.7+"
---

# withSecurityScope

*Type Property*

Specifies that you want to create a security-scoped bookmark that, when resolved, provides a security-scoped URL allowing read/write access to a file-system resource; for use in an app that adopts App Sandbox.

**Availability:** Mac Catalyst 13.0+, macOS 10.7+

```swift
static var withSecurityScope: CFURLBookmarkCreationOptions { get }
```

## See Also

### Constants

- [`preferFileIDResolutionMask`](preferfileidresolutionmask.md) — Specifies that an alias created with the bookmark data prefers resolving with its embedded file ID. *(deprecated)*
- [`minimalBookmarkMask`](minimalbookmarkmask.md) — Specifies that an alias created with the bookmark data be created with minimal information, which may make it smaller but still able to resolve in certain ways.
- [`suitableForBookmarkFile`](suitableforbookmarkfile.md) — Specifies that the bookmark data include properties required to create Finder alias files.
- [`securityScopeAllowOnlyReadAccess`](securityscopeallowonlyreadaccess.md) — When combined with the [`withSecurityScope`](withsecurityscope.md) option, specifies that you want to create a security-scoped bookmark that, when resolved, provides a security-scoped URL allowing read-only access to a file-system resour...
