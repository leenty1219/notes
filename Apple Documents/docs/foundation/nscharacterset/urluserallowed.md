---
title: "urlUserAllowed"
path: /documentation/foundation/nscharacterset/urluserallowed
url: https://developer.apple.com/documentation/foundation/nscharacterset/urluserallowed
kind: property
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# urlUserAllowed

*Type Property*

Returns the character set for characters allowed in a user URL subcomponent.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class var urlUserAllowed: CharacterSet { get }
```

## Discussion

The user component of a URL is an optional component that precedes the host component, and ends at either a colon (if a password is specified) or an `@` sign (if no password is specified). For example, in the URL `http://username:password@www.example.com/index.html`, the user component is `username`.

## See Also

### Getting Character Sets for URL Encoding

- [`urlFragmentAllowed`](urlfragmentallowed.md) — Returns the character set for characters allowed in a fragment URL component.
- [`urlHostAllowed`](urlhostallowed.md) — Returns the character set for characters allowed in a host URL subcomponent.
- [`urlPasswordAllowed`](urlpasswordallowed.md) — Returns the character set for characters allowed in a password URL subcomponent.
- [`urlPathAllowed`](urlpathallowed.md) — Returns the character set for characters allowed in a path URL component.
- [`urlQueryAllowed`](urlqueryallowed.md) — Returns the character set for characters allowed in a query URL component.
