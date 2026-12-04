---
title: "urlQueryAllowed"
path: /documentation/foundation/nscharacterset/urlqueryallowed
url: https://developer.apple.com/documentation/foundation/nscharacterset/urlqueryallowed
kind: property
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# urlQueryAllowed

*Type Property*

Returns the character set for characters allowed in a query URL component.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class var urlQueryAllowed: CharacterSet { get }
```

## Discussion

The query component of a URL is the component immediately following a question mark (`?`). For example, in the URL `http://www.example.com/index.php?key1=value1#jumpLink`, the query component is `key1=value1`.

## See Also

### Getting Character Sets for URL Encoding

- [`urlFragmentAllowed`](urlfragmentallowed.md) — Returns the character set for characters allowed in a fragment URL component.
- [`urlHostAllowed`](urlhostallowed.md) — Returns the character set for characters allowed in a host URL subcomponent.
- [`urlPasswordAllowed`](urlpasswordallowed.md) — Returns the character set for characters allowed in a password URL subcomponent.
- [`urlPathAllowed`](urlpathallowed.md) — Returns the character set for characters allowed in a path URL component.
- [`urlUserAllowed`](urluserallowed.md) — Returns the character set for characters allowed in a user URL subcomponent.
