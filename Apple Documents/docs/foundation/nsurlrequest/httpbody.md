---
title: "httpBody"
path: /documentation/foundation/nsurlrequest/httpbody
url: https://developer.apple.com/documentation/foundation/nsurlrequest/httpbody
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# httpBody

*Instance Property*

The request body.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var httpBody: Data? { get }
```

## Discussion

This data is sent as the message body of a request, as in an HTTP `POST` request.

## See Also

### Related Documentation

- [`httpBodyStream`](../nsmutableurlrequest/httpbodystream.md) — The request body as an input stream.
- [`httpBody`](../nsmutableurlrequest/httpbody.md) — The request body.

### Accessing request components

- [`httpMethod`](httpmethod.md) — The HTTP request method.
- [`url`](url.md) — The URL being requested.
- [`httpBodyStream`](httpbodystream.md) — The request body as an input stream.
- [`mainDocumentURL`](maindocumenturl.md) — The main document URL associated with the request.
