---
title: "httpBodyStream"
path: /documentation/foundation/nsurlrequest/httpbodystream
url: https://developer.apple.com/documentation/foundation/nsurlrequest/httpbodystream
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# httpBodyStream

*Instance Property*

The request body as an input stream.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var httpBodyStream: InputStream? { get }
```

## Discussion

`nil` if the body stream has not been set. The returned stream is for examination only—it is not safe to manipulate the stream in any way.

The receiver will have either an HTTP body or an HTTP body stream, only one may be set for a request. A HTTP body stream is preserved when copying an [`NSURLRequest`](../nsurlrequest.md) object, but is lost when a request is archived using the [`NSCoding`](../nscoding.md) protocol.

## See Also

### Related Documentation

- [`httpBodyStream`](../nsmutableurlrequest/httpbodystream.md) — The request body as an input stream.
- [`httpBody`](../nsmutableurlrequest/httpbody.md) — The request body.

### Accessing request components

- [`httpMethod`](httpmethod.md) — The HTTP request method.
- [`url`](url.md) — The URL being requested.
- [`httpBody`](httpbody.md) — The request body.
- [`mainDocumentURL`](maindocumenturl.md) — The main document URL associated with the request.
