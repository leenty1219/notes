---
title: "value(forHTTPHeaderField:)"
path: /documentation/foundation/urlrequest/value(forhttpheaderfield:)
url: https://developer.apple.com/documentation/foundation/urlrequest/value(forhttpheaderfield:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# value(forHTTPHeaderField:)

*Instance Method*

Retrieves a header value.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func value(forHTTPHeaderField field: String) -> String?
```

## Parameters

- `field`: The header field name to use for the lookup (case-insensitive).

## Return Value

The value associated with the header field field,  or `nil` if there is no corresponding header field.

## Discussion

Note that, in keeping with the HTTP RFC, HTTP header field names are case-insensitive.

## See Also

### Accessing header fields

- [`allHTTPHeaderFields`](allhttpheaderfields.md) — A dictionary containing all of the HTTP header fields for a request.
- [`addValue(_:forHTTPHeaderField:)`](addvalue(__forhttpheaderfield_)~675336.md) — Adds a value to the header field.
- [`setValue(_:forHTTPHeaderField:)`](setvalue(__forhttpheaderfield_)~2fcf61.md) — Sets a value for the header field.
