---
title: "Bookmark Data Creation Options"
path: /documentation/corefoundation/bookmark-data-creation-options
url: https://developer.apple.com/documentation/corefoundation/bookmark-data-creation-options
kind: collectionGroup
module: Core Foundation
---

# Bookmark Data Creation Options

*API Collection*

Options used when creating bookmark data.

## Overview

When creating a bookmark, use bitwise `OR` operators to combine the options you want to specify, and provide them to the `options` parameter of the [`CFURLCreateBookmarkData(_:_:_:_:_:_:)`](cfurlcreatebookmarkdata(____________)~31bd06.md) method.

### Version-Notes

Security-scoped bookmarks are not available in versions of macOS prior to OS X v10.7.3.

## Topics

### Constants

- [`preferFileIDResolutionMask`](cfurlbookmarkcreationoptions/preferfileidresolutionmask.md) — Specifies that an alias created with the bookmark data prefers resolving with its embedded file ID. *(deprecated)*
- [`minimalBookmarkMask`](cfurlbookmarkcreationoptions/minimalbookmarkmask.md) — Specifies that an alias created with the bookmark data be created with minimal information, which may make it smaller but still able to resolve in certain ways.
- [`suitableForBookmarkFile`](cfurlbookmarkcreationoptions/suitableforbookmarkfile.md) — Specifies that the bookmark data include properties required to create Finder alias files.
- [`withSecurityScope`](cfurlbookmarkcreationoptions/withsecurityscope.md) — Specifies that you want to create a security-scoped bookmark that, when resolved, provides a security-scoped URL allowing read/write access to a file-system resource; for use in an app that adopts App Sandbox.
- [`securityScopeAllowOnlyReadAccess`](cfurlbookmarkcreationoptions/securityscopeallowonlyreadaccess.md) — When combined with the [`withSecurityScope`](cfurlbookmarkcreationoptions/withsecurityscope.md) option, specifies that you want to create a security-scoped bookmark that, when resolved, provides a security-scoped URL allowing read-only a...

## See Also

### Bookmark Data Constants

- [Bookmark Data Resolution Options](bookmark-data-resolution-options.md) — Options used when resolving bookmark data.
