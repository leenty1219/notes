---
title: "urlPasswordAllowed"
path: /documentation/foundation/nscharacterset/urlpasswordallowed
url: https://developer.apple.com/documentation/foundation/nscharacterset/urlpasswordallowed
kind: property
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# urlPasswordAllowed

*Type Property*

Returns the character set for characters allowed in a password URL subcomponent.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class var urlPasswordAllowed: CharacterSet { get }
```

## Discussion

The password component of a URL is the component immediately following the colon after the username component of the URL, and ends at the `@` sign. For example, in the URL `http://username:password@www.example.com/index.html`, the pass component is `password`.

## See Also

### Getting Character Sets for URL Encoding

- [`urlFragmentAllowed`](urlfragmentallowed.md) — Returns the character set for characters allowed in a fragment URL component.
- [`urlHostAllowed`](urlhostallowed.md) — Returns the character set for characters allowed in a host URL subcomponent.
- [`urlPathAllowed`](urlpathallowed.md) — Returns the character set for characters allowed in a path URL component.
- [`urlQueryAllowed`](urlqueryallowed.md) — Returns the character set for characters allowed in a query URL component.
- [`urlUserAllowed`](urluserallowed.md) — Returns the character set for characters allowed in a user URL subcomponent.
