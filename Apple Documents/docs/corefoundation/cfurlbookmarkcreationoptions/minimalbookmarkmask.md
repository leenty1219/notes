---
title: "minimalBookmarkMask"
path: /documentation/corefoundation/cfurlbookmarkcreationoptions/minimalbookmarkmask
url: https://developer.apple.com/documentation/corefoundation/cfurlbookmarkcreationoptions/minimalbookmarkmask
kind: property
module: Core Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# minimalBookmarkMask

*Type Property*

Specifies that an alias created with the bookmark data be created with minimal information, which may make it smaller but still able to resolve in certain ways.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var minimalBookmarkMask: CFURLBookmarkCreationOptions { get }
```

## See Also

### Constants

- [`preferFileIDResolutionMask`](preferfileidresolutionmask.md) — Specifies that an alias created with the bookmark data prefers resolving with its embedded file ID. *(deprecated)*
- [`suitableForBookmarkFile`](suitableforbookmarkfile.md) — Specifies that the bookmark data include properties required to create Finder alias files.
- [`withSecurityScope`](withsecurityscope.md) — Specifies that you want to create a security-scoped bookmark that, when resolved, provides a security-scoped URL allowing read/write access to a file-system resource; for use in an app that adopts App Sandbox.
- [`securityScopeAllowOnlyReadAccess`](securityscopeallowonlyreadaccess.md) — When combined with the [`withSecurityScope`](withsecurityscope.md) option, specifies that you want to create a security-scoped bookmark that, when resolved, provides a security-scoped URL allowing read-only access to a file-system resour...
