---
title: "preferFileIDResolution"
path: /documentation/foundation/nsurl/bookmarkcreationoptions/preferfileidresolution
url: https://developer.apple.com/documentation/foundation/nsurl/bookmarkcreationoptions/preferfileidresolution
kind: property
module: Foundation
platforms: "iOS 4.0+ (deprecated 7.0), iPadOS 4.0+ (deprecated 7.0), Mac Catalyst 4.0+ (deprecated 7.0), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# preferFileIDResolution

*Type Property*

Specifies that when creating a bookmark, upon resolution, its embedded file ID takes precedence over other sources of information (file system path, for example) when there’s a conflict.

**Availability:** iOS 4.0+ (deprecated 7.0), iPadOS 4.0+ (deprecated 7.0), Mac Catalyst 4.0+ (deprecated 7.0), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
static var preferFileIDResolution: NSURL.BookmarkCreationOptions { get }
```

## See Also

### Options

- [`minimalBookmark`](minimalbookmark.md) — Specifies that when creating a bookmark, it includes minimal information.
- [`suitableForBookmarkFile`](suitableforbookmarkfile.md) — Specifies that the bookmark data includes the required properties for creating Finder alias files.
- [`withSecurityScope`](withsecurityscope.md) — Specifies that when creating a security-scoped bookmark, upon resolution, it provides a security-scoped URL allowing read/write access to a file-system resource.
- [`securityScopeAllowOnlyReadAccess`](securityscopeallowonlyreadaccess.md) — Specifies that when creating a security-scoped bookmark, upon resolution, it provides a security-scoped URL allowing read-only access to a file-system resource.
- [`withoutImplicitSecurityScope`](withoutimplicitsecurityscope.md) — Prevents inclusion of a bookmark’s implicit ephemeral security scope, when creating one without security scope.
