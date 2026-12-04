---
title: "securityScopeAllowOnlyReadAccess"
path: /documentation/foundation/nsurl/bookmarkcreationoptions/securityscopeallowonlyreadaccess
url: https://developer.apple.com/documentation/foundation/nsurl/bookmarkcreationoptions/securityscopeallowonlyreadaccess
kind: property
module: Foundation
platforms: "macOS 10.7+"
---

# securityScopeAllowOnlyReadAccess

*Type Property*

Specifies that when creating a security-scoped bookmark, upon resolution, it provides a security-scoped URL allowing read-only access to a file-system resource.

**Availability:** macOS 10.7+

```swift
static var securityScopeAllowOnlyReadAccess: NSURL.BookmarkCreationOptions { get }
```

## Discussion

This option is only meaningful when used along with the [`withSecurityScope`](withsecurityscope.md) option,

Use this option in an app that adopts App Sandbox. For more information, see [App Sandbox Design Guide](https://developer.apple.com/library/archive/documentation/Security/Conceptual/AppSandboxDesignGuide/AboutAppSandbox/AboutAppSandbox.html#//apple_ref/doc/uid/TP40011183).

## See Also

### Options

- [`minimalBookmark`](minimalbookmark.md) — Specifies that when creating a bookmark, it includes minimal information.
- [`suitableForBookmarkFile`](suitableforbookmarkfile.md) — Specifies that the bookmark data includes the required properties for creating Finder alias files.
- [`withSecurityScope`](withsecurityscope.md) — Specifies that when creating a security-scoped bookmark, upon resolution, it provides a security-scoped URL allowing read/write access to a file-system resource.
- [`withoutImplicitSecurityScope`](withoutimplicitsecurityscope.md) — Prevents inclusion of a bookmark’s implicit ephemeral security scope, when creating one without security scope.
- [`preferFileIDResolution`](preferfileidresolution.md) — Specifies that when creating a bookmark, upon resolution, its embedded file ID takes precedence over other sources of information (file system path, for example) when there’s a conflict. *(deprecated)*
