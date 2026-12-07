---
title: "addValue(_:forHTTPHeaderField:)"
path: /documentation/foundation/urlrequest/addvalue(_:forhttpheaderfield:)
url: https://developer.apple.com/documentation/foundation/urlrequest/addvalue(_:forhttpheaderfield:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# addValue(_:forHTTPHeaderField:)

*Instance Method*

Adds a value to the header field.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
mutating func addValue(_ value: String, forHTTPHeaderField field: String)
```

## Parameters

- `value`: The value for the header field.
- `field`: The name of the header field. In keeping with the HTTP RFC, HTTP header field names are case insensitive.

## Discussion

This method provides the ability to add values to header fields incrementally. If a value was previously set for the specified field, the supplied value is appended to the existing value using the appropriate field delimiter (a comma).

Certain header fields are reserved (see [Reserved HTTP headers](../nsurlrequest.md#Reserved-HTTP-headers)). Do not use this method to change such headers.

## See Also

### Accessing header fields

- [`allHTTPHeaderFields`](allhttpheaderfields.md) — A dictionary containing all of the HTTP header fields for a request.
- [`setValue(_:forHTTPHeaderField:)`](setvalue(__forhttpheaderfield_)~2fcf61.md) — Sets a value for the header field.
- [`value(forHTTPHeaderField:)`](value(forhttpheaderfield_)~4a6550.md) — Retrieves a header value.
