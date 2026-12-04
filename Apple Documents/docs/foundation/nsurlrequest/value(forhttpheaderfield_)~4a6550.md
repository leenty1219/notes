---
title: "value(forHTTPHeaderField:)"
path: /documentation/foundation/nsurlrequest/value(forhttpheaderfield:)
url: https://developer.apple.com/documentation/foundation/nsurlrequest/value(forhttpheaderfield:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# value(forHTTPHeaderField:)

*Instance Method*

Returns the value of the specified HTTP header field.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func value(forHTTPHeaderField field: String) -> String?
```

## Parameters

- `field`: The name of the header field whose value is to be returned. In keeping with the HTTP RFC, HTTP header field names are case-insensitive.

## Return Value

The value associated with the header field `field`, or `nil` if there is no corresponding header field.

## See Also

### Related Documentation

- [`addValue(_:forHTTPHeaderField:)`](../nsmutableurlrequest/addvalue(__forhttpheaderfield_)~675336.md) — Adds a value to the header field.
- [`setValue(_:forHTTPHeaderField:)`](../nsmutableurlrequest/setvalue(__forhttpheaderfield_)~2fcf61.md) — Sets a value for the header field.

### Getting header fields

- [`allHTTPHeaderFields`](allhttpheaderfields.md) — A dictionary containing all of the HTTP header fields for a request.
