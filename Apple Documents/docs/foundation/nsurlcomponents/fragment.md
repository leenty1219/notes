---
title: "fragment"
path: /documentation/foundation/nsurlcomponents/fragment
url: https://developer.apple.com/documentation/foundation/nsurlcomponents/fragment
kind: property
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# fragment

*Instance Property*

The fragment URL component (the part after a `#` symbol), or nil if not present.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var fragment: String? { get set }
```

## Discussion

For example, in the URL `http://www.example.com/index.html#jumpLocation`, the fragment is `jumpLocation`.

## See Also

### Accessing components in native format

- [`host`](host.md) — The host URL subcomponent, or nil if not present.
- [`encodedHost`](encodedhost.md) — The host subcomponent, percent-encoded.
- [`password`](password.md) — The password URL subcomponent, or nil if not present.
- [`path`](path.md) — The path URL component, or nil if not present.
- [`port`](port.md) — The port number URL component, or nil if not present.
- [`query`](query.md) — The query URL component as a string, or nil if not present.
- [`queryItems`](queryitems.md) — The query URL component as an array of name/value pairs.
- [`scheme`](scheme.md) — The scheme URL component, or nil if not present.
- [`user`](user.md) — The username URL subcomponent, or nil if not present.
