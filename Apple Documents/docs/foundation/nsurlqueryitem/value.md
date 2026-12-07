---
title: "value"
path: /documentation/foundation/nsurlqueryitem/value
url: https://developer.apple.com/documentation/foundation/nsurlqueryitem/value
kind: property
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# value

*Instance Property*

The value for the query item.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var value: String? { get }
```

## Discussion

For example, in the URL `http://www.apple.com/search/?q=iPad`, the `value` parameter is `iPad`.

This string is not percent-encoded.

## See Also

### Related Documentation

- [`queryItems`](../nsurlcomponents/queryitems.md) — The query URL component as an array of name/value pairs.

### Reading a Query Item’s Name and Value

- [`name`](name.md) — The name of the query item.
