---
title: "allHTTPHeaderFields"
path: /documentation/foundation/urlrequest/allhttpheaderfields
url: https://developer.apple.com/documentation/foundation/urlrequest/allhttpheaderfields
kind: property
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# allHTTPHeaderFields

*Instance Property*

A dictionary containing all of the HTTP header fields for a request.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var allHTTPHeaderFields: [String : String]? { get set }
```

## Discussion

Certain header fields are reserved (see [Reserved HTTP headers](../nsurlrequest.md#Reserved-HTTP-headers)). Do not use this property to set such headers.

## See Also

### Accessing header fields

- [`addValue(_:forHTTPHeaderField:)`](addvalue(__forhttpheaderfield_)~675336.md) — Adds a value to the header field.
- [`setValue(_:forHTTPHeaderField:)`](setvalue(__forhttpheaderfield_)~2fcf61.md) — Sets a value for the header field.
- [`value(forHTTPHeaderField:)`](value(forhttpheaderfield_)~4a6550.md) — Retrieves a header value.
