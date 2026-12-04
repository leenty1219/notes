---
title: "withSecurityScope"
path: /documentation/foundation/nsurl/bookmarkcreationoptions/withsecurityscope
url: https://developer.apple.com/documentation/foundation/nsurl/bookmarkcreationoptions/withsecurityscope
kind: property
module: Foundation
platforms: "macOS 10.7+"
---

# withSecurityScope

*Type Property*

Specifies that when creating a security-scoped bookmark, upon resolution, it provides a security-scoped URL allowing read/write access to a file-system resource.

**Availability:** macOS 10.7+

```swift
static var withSecurityScope: NSURL.BookmarkCreationOptions { get }
```

## Discussion

For use in an app that adopts App Sandbox. For more information, see [App Sandbox Design Guide](https://developer.apple.com/library/archive/documentation/Security/Conceptual/AppSandboxDesignGuide/AboutAppSandbox/AboutAppSandbox.html#//apple_ref/doc/uid/TP40011183).

> **Note**
>
>  This flag can’t be used in conjunction with either [`minimalBookmark`](minimalbookmark.md) or [`suitableForBookmarkFile`](suitableforbookmarkfile.md).

## See Also

### Options

- [`minimalBookmark`](minimalbookmark.md) — Specifies that when creating a bookmark, it includes minimal information.
- [`suitableForBookmarkFile`](suitableforbookmarkfile.md) — Specifies that the bookmark data includes the required properties for creating Finder alias files.
- [`securityScopeAllowOnlyReadAccess`](securityscopeallowonlyreadaccess.md) — Specifies that when creating a security-scoped bookmark, upon resolution, it provides a security-scoped URL allowing read-only access to a file-system resource.
- [`withoutImplicitSecurityScope`](withoutimplicitsecurityscope.md) — Prevents inclusion of a bookmark’s implicit ephemeral security scope, when creating one without security scope.
- [`preferFileIDResolution`](preferfileidresolution.md) — Specifies that when creating a bookmark, upon resolution, its embedded file ID takes precedence over other sources of information (file system path, for example) when there’s a conflict. *(deprecated)*
