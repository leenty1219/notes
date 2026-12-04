---
title: "response"
path: /documentation/foundation/urlsessiontasktransactionmetrics/response
url: https://developer.apple.com/documentation/foundation/urlsessiontasktransactionmetrics/response
kind: property
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# response

*Instance Property*

The transaction response.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
@NSCopying var response: URLResponse? { get }
```

## Discussion

This property is `nil` if an error occurred and no response was generated.

## See Also

### Accessing request and response

- [`request`](request.md) — The transaction request.
