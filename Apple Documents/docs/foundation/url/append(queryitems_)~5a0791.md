---
title: "append(queryItems:)"
path: /documentation/foundation/url/append(queryitems:)
url: https://developer.apple.com/documentation/foundation/url/append(queryitems:)
kind: method
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# append(queryItems:)

*Instance Method*

Appends a list of query items to the URL.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
mutating func append(queryItems: [URLQueryItem])
```

## Parameters

- `queryItems`: An array of [`URLQueryItem`](../urlqueryitem.md) instances to append to the URL.

## See Also

### Adding query items

- [`appending(queryItems:)`](appending(queryitems_)~c7cf62.md) — Returns a new URL formed by appending a list of query items to the URL.
- [`URLQueryItem`](../urlqueryitem.md) — A single name-value pair from the query portion of a URL.
