---
title: "urlPathAllowed"
path: /documentation/foundation/nscharacterset/urlpathallowed
url: https://developer.apple.com/documentation/foundation/nscharacterset/urlpathallowed
kind: property
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# urlPathAllowed

*Type Property*

Returns the character set for characters allowed in a path URL component.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class var urlPathAllowed: CharacterSet { get }
```

## Discussion

The path component of a URL is the component immediately following the host component (if present). It ends wherever the query or fragment component begins. For example, in the URL `http://www.example.com/index.php?key1=value1`, the path component is `/index.php`.

## See Also

### Getting Character Sets for URL Encoding

- [`urlFragmentAllowed`](urlfragmentallowed.md) — Returns the character set for characters allowed in a fragment URL component.
- [`urlHostAllowed`](urlhostallowed.md) — Returns the character set for characters allowed in a host URL subcomponent.
- [`urlPasswordAllowed`](urlpasswordallowed.md) — Returns the character set for characters allowed in a password URL subcomponent.
- [`urlQueryAllowed`](urlqueryallowed.md) — Returns the character set for characters allowed in a query URL component.
- [`urlUserAllowed`](urluserallowed.md) — Returns the character set for characters allowed in a user URL subcomponent.
