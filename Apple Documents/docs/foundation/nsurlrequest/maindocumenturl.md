---
title: "mainDocumentURL"
path: /documentation/foundation/nsurlrequest/maindocumenturl
url: https://developer.apple.com/documentation/foundation/nsurlrequest/maindocumenturl
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# mainDocumentURL

*Instance Property*

The main document URL associated with the request.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var mainDocumentURL: URL? { get }
```

## Discussion

This URL is used for the cookie “same domain as main document” policy.

## See Also

### Related Documentation

- [`mainDocumentURL`](../nsmutableurlrequest/maindocumenturl.md) — The main document URL.

### Accessing request components

- [`httpMethod`](httpmethod.md) — The HTTP request method.
- [`url`](url.md) — The URL being requested.
- [`httpBody`](httpbody.md) — The request body.
- [`httpBodyStream`](httpbodystream.md) — The request body as an input stream.
