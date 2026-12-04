---
title: "appending(queryItems:)"
path: /documentation/foundation/url/appending(queryitems:)
url: https://developer.apple.com/documentation/foundation/url/appending(queryitems:)
kind: method
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# appending(queryItems:)

*Instance Method*

Returns a new URL formed by appending a list of query items to the URL.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
func appending(queryItems: [URLQueryItem]) -> URL
```

## Parameters

- `queryItems`: An array of [`URLQueryItem`](../urlqueryitem.md) instances to append to the URL.

## See Also

### Adding query items

- [`append(queryItems:)`](append(queryitems_)~5a0791.md) — Appends a list of query items to the URL.
- [`URLQueryItem`](../urlqueryitem.md) — A single name-value pair from the query portion of a URL.
