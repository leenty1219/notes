---
title: "httpMethod"
path: /documentation/foundation/nsurlrequest/httpmethod
url: https://developer.apple.com/documentation/foundation/nsurlrequest/httpmethod
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# httpMethod

*Instance Property*

The HTTP request method.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var httpMethod: String? { get }
```

## Discussion

The default HTTP method is “GET”.

## See Also

### Related Documentation

- [`httpMethod`](../nsmutableurlrequest/httpmethod.md) — The HTTP request method.

### Accessing request components

- [`url`](url.md) — The URL being requested.
- [`httpBody`](httpbody.md) — The request body.
- [`httpBodyStream`](httpbodystream.md) — The request body as an input stream.
- [`mainDocumentURL`](maindocumenturl.md) — The main document URL associated with the request.
