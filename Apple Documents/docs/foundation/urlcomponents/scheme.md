---
title: "scheme"
path: /documentation/foundation/urlcomponents/scheme
url: https://developer.apple.com/documentation/foundation/urlcomponents/scheme
kind: property
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# scheme

*Instance Property*

The scheme subcomponent of the URL.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var scheme: String? { get set }
```

## Discussion

The getter for this property removes any percent encoding this component may have (if the component allows percent encoding). Setting this property assumes the subcomponent or component string is not percent encoded and will add percent encoding (if the component allows percent encoding). Attempting to set the scheme with an invalid scheme string will cause an exception.

## See Also

### Accessing components in native format

- [`fragment`](fragment.md) — The fragment subcomponent.
- [`host`](host.md) — The host subcomponent.
- [`encodedHost`](encodedhost.md) — The host subcomponent, percent-encoded.
- [`password`](password.md) — The password subcomponent of the URL.
- [`path`](path.md) — The path subcomponent.
- [`port`](port.md) — The port subcomponent.
- [`query`](query.md) — The query subcomponent.
- [`queryItems`](queryitems.md) — An array of query items for the URL in the order in which they appear in the original query string.
- [`user`](user.md) — The user subcomponent of the URL.
