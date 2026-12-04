---
title: "httpBody"
path: /documentation/foundation/nsmutableurlrequest/httpbody
url: https://developer.apple.com/documentation/foundation/nsmutableurlrequest/httpbody
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# httpBody

*Instance Property*

The request body.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var httpBody: Data? { get set }
```

## Discussion

The request body is sent as the message body of the request, as in an HTTP `POST` request. Setting the HTTP body data clears any input stream in [`httpBodyStream`](httpbodystream.md). These values are mutually exclusive.

## See Also

### Accessing request components

- [`httpMethod`](httpmethod.md) — The HTTP request method.
- [`url`](url.md) — The URL being requested.
- [`httpBodyStream`](httpbodystream.md) — The request body as an input stream.
- [`mainDocumentURL`](maindocumenturl.md) — The main document URL.
