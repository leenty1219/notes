---
title: "setValue(_:forHTTPHeaderField:)"
path: /documentation/foundation/urlrequest/setvalue(_:forhttpheaderfield:)
url: https://developer.apple.com/documentation/foundation/urlrequest/setvalue(_:forhttpheaderfield:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# setValue(_:forHTTPHeaderField:)

*Instance Method*

Sets a value for the header field.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
mutating func setValue(_ value: String?, forHTTPHeaderField field: String)
```

## Parameters

- `value`: The new value for the header field. Any existing value for the field is replaced by the new value.
- `field`: The name of the header field to set. In keeping with the HTTP RFC, HTTP header field names are case insensitive.

## Mentioned in

- [Uploading data to a website](../uploading-data-to-a-website.md)

## Discussion

Certain header fields are reserved. Do not use this method to set such headers. Specifically, there is no need for you to set the `Content-Length` header. See [Reserved HTTP headers](../nsurlrequest.md#Reserved-HTTP-headers).

## See Also

### Accessing header fields

- [`allHTTPHeaderFields`](allhttpheaderfields.md) — A dictionary containing all of the HTTP header fields for a request.
- [`addValue(_:forHTTPHeaderField:)`](addvalue(__forhttpheaderfield_)~675336.md) — Adds a value to the header field.
- [`value(forHTTPHeaderField:)`](value(forhttpheaderfield_)~4a6550.md) — Retrieves a header value.
