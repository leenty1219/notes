---
title: "name"
path: /documentation/foundation/nsurlqueryitem/name
url: https://developer.apple.com/documentation/foundation/nsurlqueryitem/name
kind: property
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# name

*Instance Property*

The name of the query item.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var name: String { get }
```

## Discussion

For example, in the URL `http://www.apple.com/search/?q=iPad`, the `name` parameter is `q`.

This string is not percent-encoded.

## See Also

### Related Documentation

- [`queryItems`](../nsurlcomponents/queryitems.md) — The query URL component as an array of name/value pairs.

### Reading a Query Item’s Name and Value

- [`value`](value.md) — The value for the query item.
