---
title: "allHTTPHeaderFields"
path: /documentation/foundation/nsmutableurlrequest/allhttpheaderfields
url: https://developer.apple.com/documentation/foundation/nsmutableurlrequest/allhttpheaderfields
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# allHTTPHeaderFields

*Instance Property*

A dictionary containing all of the HTTP header fields for a request.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var allHTTPHeaderFields: [String : String]? { get set }
```

## Discussion

Certain header fields are reserved (see [Reserved HTTP headers](../nsurlrequest.md#Reserved-HTTP-headers)). Do not use this property to set such headers.

## See Also

### Accessing header fields

- [`addValue(_:forHTTPHeaderField:)`](addvalue(__forhttpheaderfield_)~675336.md) — Adds a value to the header field.
- [`setValue(_:forHTTPHeaderField:)`](setvalue(__forhttpheaderfield_)~2fcf61.md) — Sets a value for the header field.
