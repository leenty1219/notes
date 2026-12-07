---
title: "preferFileIDResolutionMask"
path: /documentation/corefoundation/cfurlbookmarkcreationoptions/preferfileidresolutionmask
url: https://developer.apple.com/documentation/corefoundation/cfurlbookmarkcreationoptions/preferfileidresolutionmask
kind: property
module: Core Foundation
platforms: "iOS 4.0+ (deprecated 7.0), iPadOS 4.0+ (deprecated 7.0), Mac Catalyst 4.0+ (deprecated 7.0), tvOS 9.0+, visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# preferFileIDResolutionMask

*Type Property*

Specifies that an alias created with the bookmark data prefers resolving with its embedded file ID.

**Availability:** iOS 4.0+ (deprecated 7.0), iPadOS 4.0+ (deprecated 7.0), Mac Catalyst 4.0+ (deprecated 7.0), tvOS 9.0+, visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
static var preferFileIDResolutionMask: CFURLBookmarkCreationOptions { get }
```

## See Also

### Constants

- [`minimalBookmarkMask`](minimalbookmarkmask.md) — Specifies that an alias created with the bookmark data be created with minimal information, which may make it smaller but still able to resolve in certain ways.
- [`suitableForBookmarkFile`](suitableforbookmarkfile.md) — Specifies that the bookmark data include properties required to create Finder alias files.
- [`withSecurityScope`](withsecurityscope.md) — Specifies that you want to create a security-scoped bookmark that, when resolved, provides a security-scoped URL allowing read/write access to a file-system resource; for use in an app that adopts App Sandbox.
- [`securityScopeAllowOnlyReadAccess`](securityscopeallowonlyreadaccess.md) — When combined with the [`withSecurityScope`](withsecurityscope.md) option, specifies that you want to create a security-scoped bookmark that, when resolved, provides a security-scoped URL allowing read-only access to a file-system resour...
