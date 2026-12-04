---
title: "urlFragmentAllowed"
path: /documentation/foundation/nscharacterset/urlfragmentallowed
url: https://developer.apple.com/documentation/foundation/nscharacterset/urlfragmentallowed
kind: property
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# urlFragmentAllowed

*Type Property*

Returns the character set for characters allowed in a fragment URL component.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class var urlFragmentAllowed: CharacterSet { get }
```

## Discussion

The fragment component of a URL is the component after a `#` symbol. For example, in the URL `http://www.example.com/index.html#jumpLocation`, the fragment is `jumpLocation`.

## See Also

### Getting Character Sets for URL Encoding

- [`urlHostAllowed`](urlhostallowed.md) — Returns the character set for characters allowed in a host URL subcomponent.
- [`urlPasswordAllowed`](urlpasswordallowed.md) — Returns the character set for characters allowed in a password URL subcomponent.
- [`urlPathAllowed`](urlpathallowed.md) — Returns the character set for characters allowed in a path URL component.
- [`urlQueryAllowed`](urlqueryallowed.md) — Returns the character set for characters allowed in a query URL component.
- [`urlUserAllowed`](urluserallowed.md) — Returns the character set for characters allowed in a user URL subcomponent.
