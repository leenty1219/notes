---
title: "suitableForBookmarkFile"
path: /documentation/foundation/nsurl/bookmarkcreationoptions/suitableforbookmarkfile
url: https://developer.apple.com/documentation/foundation/nsurl/bookmarkcreationoptions/suitableforbookmarkfile
kind: property
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# suitableForBookmarkFile

*Type Property*

Specifies that the bookmark data includes the required properties for creating Finder alias files.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var suitableForBookmarkFile: NSURL.BookmarkCreationOptions { get }
```

## See Also

### Options

- [`minimalBookmark`](minimalbookmark.md) — Specifies that when creating a bookmark, it includes minimal information.
- [`withSecurityScope`](withsecurityscope.md) — Specifies that when creating a security-scoped bookmark, upon resolution, it provides a security-scoped URL allowing read/write access to a file-system resource.
- [`securityScopeAllowOnlyReadAccess`](securityscopeallowonlyreadaccess.md) — Specifies that when creating a security-scoped bookmark, upon resolution, it provides a security-scoped URL allowing read-only access to a file-system resource.
- [`withoutImplicitSecurityScope`](withoutimplicitsecurityscope.md) — Prevents inclusion of a bookmark’s implicit ephemeral security scope, when creating one without security scope.
- [`preferFileIDResolution`](preferfileidresolution.md) — Specifies that when creating a bookmark, upon resolution, its embedded file ID takes precedence over other sources of information (file system path, for example) when there’s a conflict. *(deprecated)*
